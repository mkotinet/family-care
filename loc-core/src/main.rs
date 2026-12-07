mod config;
mod db;
mod geofence;
mod ingest;
mod outbox;
mod watchdog;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{any, get, post},
    Json, Router,
};
use config::{now_kst, now_kst_str, AppConfig};
use db::{
    enqueue_outbox, ensure_tables, get_member_info, load_family_places, load_guard_state, open_db,
    save_guard_state, upsert_location_and_history, verify_api_key, verify_user_token,
};
use futures_util::{SinkExt, StreamExt};
use geofence::{compute_landmark, evaluate_battery, evaluate_geofence, BatteryAlert, PlaceTransition};
use ingest::{parse_home_assistant, parse_overland, parse_owntracks, parse_traccar, NormalizedFix};
use outbox::{build_n8n_event_payload, run_outbox_dispatcher};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;
use tracing::{info, warn};
use watchdog::run_stale_watchdog;

struct AppState {
    cfg: Arc<AppConfig>,
    http: reqwest::Client,
    ws_tx: broadcast::Sender<String>,
    last_ingest_ts: Mutex<HashMap<String, i64>>,
}

#[derive(Debug, Deserialize)]
struct AuthQuery {
    key: Option<String>,
    api_key: Option<String>,
    lat: Option<f64>,
    lon: Option<f64>,
    accuracy: Option<f64>,
    acc: Option<f64>,
    batt: Option<f64>,
    battery: Option<f64>,
    speed: Option<f64>,
}

fn extract_key(headers: &HeaderMap, query: &AuthQuery, body: Option<&Value>) -> String {
    if let Some(v) = headers.get("x-shortcut-key").and_then(|h| h.to_str().ok()) {
        if !v.trim().is_empty() {
            return v.trim().to_string();
        }
    }
    if let Some(v) = headers.get("authorization").and_then(|h| h.to_str().ok()) {
        let stripped = v.strip_prefix("Bearer ").unwrap_or(v).trim();
        if !stripped.is_empty() {
            return stripped.to_string();
        }
    }
    if let Some(ref k) = query.key {
        if !k.trim().is_empty() {
            return k.trim().to_string();
        }
    }
    if let Some(ref k) = query.api_key {
        if !k.trim().is_empty() {
            return k.trim().to_string();
        }
    }
    if let Some(b) = body {
        if let Some(k) = b.get("key").or_else(|| b.get("api_key")).and_then(|v| v.as_str()) {
            return k.trim().to_string();
        }
    }
    String::new()
}

fn process_fix(state: &AppState, username: &str, fix: &NormalizedFix) -> Result<Value, String> {
    let now_dt = now_kst();
    let now_str = now_dt.format("%Y-%m-%d %H:%M:%S").to_string();

    // Debounce burst GPS floods (ignore identical user bursts < 5 seconds apart unless transition)
    let now_unix = now_dt.timestamp();
    {
        let mut guard = state.last_ingest_ts.lock().unwrap();
        if let Some(&prev_ts) = guard.get(username) {
            if now_unix - prev_ts < 5 {
                return Ok(json!({"success": true, "debounced": true, "username": username}));
            }
        }
        guard.insert(username.to_string(), now_unix);
    }

    let conn = open_db(&state.cfg.db_path).map_err(|e| format!("db open: {}", e))?;
    let places = load_family_places(&conn).map_err(|e| format!("places: {}", e))?;
    let member = get_member_info(&conn, username).map_err(|e| format!("member: {}", e))?;
    let landmark = compute_landmark(fix.lat, fix.lon, &places);
    let battery_val = fix.battery.unwrap_or(100);

    upsert_location_and_history(
        &conn,
        username,
        fix.lat,
        fix.lon,
        fix.accuracy,
        &landmark,
        battery_val,
        fix.is_charging,
        fix.is_moving,
        fix.speed_mps,
        &fix.provider,
        &now_str,
    )
    .map_err(|e| format!("upsert loc: {}", e))?;

    let mut guard_state = load_guard_state(&conn, username).map_err(|e| format!("guard load: {}", e))?;
    let transition = evaluate_geofence(
        &mut guard_state,
        fix.lat,
        fix.lon,
        fix.accuracy,
        &places,
        state.cfg.hysteresis_exit_buffer_m,
        state.cfg.max_accuracy_for_geofence_m,
        &now_str,
    );
    let batt_alert = evaluate_battery(
        &mut guard_state,
        fix.battery,
        fix.is_charging,
        state.cfg.battery_warn_pct,
        state.cfg.battery_crit_pct,
        now_dt,
        &now_str,
    );
    save_guard_state(&conn, &guard_state, &now_str).map_err(|e| format!("guard save: {}", e))?;

    let mut primary_event_type: Option<&'static str> = None;
    let mut py_place_name: Option<String> = None;
    let mut py_place_icon: Option<String> = None;
    let mut py_prev_name: Option<String> = None;

    match &transition {
        PlaceTransition::Entered {
            place_id,
            place_name,
            place_icon,
            prev_place_name,
        } => {
            primary_event_type = Some("PLACE_ENTER");
            py_place_name = Some(place_name.clone());
            py_place_icon = Some(place_icon.clone());
            py_prev_name = prev_place_name.clone();
            let payload = build_n8n_event_payload(
                &state.cfg,
                "PLACE_ENTER",
                &member,
                Some(*place_id),
                Some(place_name),
                Some(place_icon),
                prev_place_name.as_deref(),
                Some(fix.lat),
                Some(fix.lon),
                Some(fix.accuracy),
                Some(&landmark),
                &fix.provider,
                fix.battery,
                fix.is_charging,
                None,
                &now_str,
            );
            let _ = enqueue_outbox(&conn, "PLACE_ENTER", username, &payload.to_string(), &now_str);
        }
        PlaceTransition::Exited {
            prev_place_id,
            prev_place_name,
        } => {
            primary_event_type = Some("PLACE_EXIT");
            py_prev_name = Some(prev_place_name.clone());
            let payload = build_n8n_event_payload(
                &state.cfg,
                "PLACE_EXIT",
                &member,
                Some(*prev_place_id),
                None,
                Some("🚶"),
                Some(prev_place_name),
                Some(fix.lat),
                Some(fix.lon),
                Some(fix.accuracy),
                Some(&landmark),
                &fix.provider,
                fix.battery,
                fix.is_charging,
                None,
                &now_str,
            );
            let _ = enqueue_outbox(&conn, "PLACE_EXIT", username, &payload.to_string(), &now_str);
        }
        PlaceTransition::None => {}
    }

    match batt_alert {
        BatteryAlert::Critical(pct) => {
            if primary_event_type.is_none() {
                primary_event_type = Some("BATTERY_CRITICAL");
            }
            let payload = build_n8n_event_payload(
                &state.cfg,
                "BATTERY_CRITICAL",
                &member,
                guard_state.current_place_id,
                guard_state.current_place_name.as_deref(),
                Some("🪫"),
                None,
                Some(fix.lat),
                Some(fix.lon),
                Some(fix.accuracy),
                Some(&landmark),
                &fix.provider,
                Some(pct),
                fix.is_charging,
                None,
                &now_str,
            );
            let _ = enqueue_outbox(&conn, "BATTERY_CRITICAL", username, &payload.to_string(), &now_str);
        }
        BatteryAlert::Low(pct) => {
            if primary_event_type.is_none() {
                primary_event_type = Some("BATTERY_LOW");
            }
            let payload = build_n8n_event_payload(
                &state.cfg,
                "BATTERY_LOW",
                &member,
                guard_state.current_place_id,
                guard_state.current_place_name.as_deref(),
                Some("🔋"),
                None,
                Some(fix.lat),
                Some(fix.lon),
                Some(fix.accuracy),
                Some(&landmark),
                &fix.provider,
                Some(pct),
                fix.is_charging,
                None,
                &now_str,
            );
            let _ = enqueue_outbox(&conn, "BATTERY_LOW", username, &payload.to_string(), &now_str);
        }
        BatteryAlert::None => {}
    }

    // Live WebSocket broadcast to connected family.danminlove.com clients
    let ws_msg = json!({
        "type": "location_update",
        "username": username,
        "role_title": member.role_title,
        "lat": fix.lat,
        "lon": fix.lon,
        "accuracy": fix.accuracy,
        "battery_level": battery_val,
        "is_charging": fix.is_charging,
        "speed_kmh": (fix.speed_mps * 3.6 * 10.0).round() / 10.0,
        "landmark": landmark,
        "provider": fix.provider,
        "event_type": primary_event_type,
        "updated_at": now_str,
    });
    let _ = state.ws_tx.send(ws_msg.to_string());

    // Async non-blocking Python enrichment (Kakao reverse-geocode + chat + VAPID web push)
    let py_url = state.cfg.python_internal_url.clone();
    let py_secret = state.cfg.internal_sync_secret.clone();
    let http_c = state.http.clone();
    let py_body = json!({
        "username": username,
        "lat": fix.lat,
        "lon": fix.lon,
        "battery": fix.battery,
        "event_type": primary_event_type.unwrap_or(""),
        "place_name": py_place_name,
        "place_icon": py_place_icon,
        "prev_place_name": py_prev_name,
    });
    tokio::spawn(async move {
        let mut req = http_c
            .post(py_url)
            .timeout(std::time::Duration::from_secs(4))
            .json(&py_body);
        if !py_secret.is_empty() {
            req = req.header("X-Internal-Secret", py_secret);
        }
        if let Err(e) = req.send().await {
            warn!("python enrichment call failed: {}", e);
        }
    });

    Ok(json!({
        "success": true,
        "username": username,
        "provider": fix.provider,
        "landmark": landmark,
        "event_type": primary_event_type,
        "updated_at": now_str,
    }))
}

async fn healthz() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "family-loc-core",
        "time_kst": now_kst_str(),
    }))
}

async fn ingest_owntracks(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let key = extract_key(&headers, &query, Some(&body));
    let now_str = now_kst_str();
    let username = match open_db(&state.cfg.db_path).and_then(|c| verify_api_key(&c, &key, &now_str)) {
        Ok(Some(u)) => u,
        _ => return (StatusCode::UNAUTHORIZED, Json(json!({"error": "invalid key"}))),
    };

    match parse_owntracks(&body) {
        Some(fix) => match process_fix(&state, &username, &fix) {
            // OwnTracks expects a JSON array response `[]` on HTTP mode
            Ok(_) => (StatusCode::OK, Json(json!([]))),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))),
        },
        None => (StatusCode::OK, Json(json!([]))),
    }
}

async fn ingest_overland(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let key = extract_key(&headers, &query, Some(&body));
    let now_str = now_kst_str();
    let username = match open_db(&state.cfg.db_path).and_then(|c| verify_api_key(&c, &key, &now_str)) {
        Ok(Some(u)) => u,
        _ => return (StatusCode::UNAUTHORIZED, Json(json!({"error": "invalid key"}))),
    };

    let fixes = parse_overland(&body);
    // Process latest fix (or last 3 in batch) so Overland battery batches stay fast
    let start = fixes.len().saturating_sub(3);
    for fix in &fixes[start..] {
        let _ = process_fix(&state, &username, fix);
    }
    // Overland protocol requires `{"result":"ok"}`
    (StatusCode::OK, Json(json!({"result": "ok", "accepted": fixes.len()})))
}

async fn ingest_traccar(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
    body: Option<Json<Value>>,
) -> impl IntoResponse {
    let body_val = body.map(|Json(v)| v);
    let key = extract_key(&headers, &query, body_val.as_ref());
    let now_str = now_kst_str();
    let username = match open_db(&state.cfg.db_path).and_then(|c| verify_api_key(&c, &key, &now_str)) {
        Ok(Some(u)) => u,
        _ => return (StatusCode::UNAUTHORIZED, Json(json!({"error": "invalid key"}))),
    };

    let fix = parse_traccar(
        query.lat,
        query.lon,
        query.accuracy.or(query.acc),
        query.batt.or(query.battery),
        query.speed,
        body_val.as_ref(),
    );
    match fix {
        Some(f) => match process_fix(&state, &username, &f) {
            Ok(res) => (StatusCode::OK, Json(res)),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))),
        },
        None => (StatusCode::BAD_REQUEST, Json(json!({"error": "lat/lon required"}))),
    }
}

async fn ingest_ha(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<AuthQuery>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let key = extract_key(&headers, &query, Some(&body));
    let now_str = now_kst_str();
    let username = match open_db(&state.cfg.db_path).and_then(|c| verify_api_key(&c, &key, &now_str)) {
        Ok(Some(u)) => u,
        _ => return (StatusCode::UNAUTHORIZED, Json(json!({"error": "invalid key"}))),
    };

    match parse_home_assistant(&body) {
        Some(f) => match process_fix(&state, &username, &f) {
            Ok(res) => (StatusCode::OK, Json(res)),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({"error": e}))),
        },
        None => (StatusCode::BAD_REQUEST, Json(json!({"error": "lat/lon required"}))),
    }
}

#[derive(Debug, Deserialize)]
struct WsAuthQuery {
    token: Option<String>,
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(q): Query<WsAuthQuery>,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    let token = q.token.unwrap_or_default();
    let authed = open_db(&state.cfg.db_path)
        .and_then(|c| verify_user_token(&c, &token))
        .ok()
        .flatten();
    if authed.is_none() {
        return (StatusCode::UNAUTHORIZED, Json(json!({"error": "family auth token required"}))).into_response();
    }
    ws.on_upgrade(move |socket| handle_ws(socket, state)).into_response()
}

async fn handle_ws(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.ws_tx.subscribe();

    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        if matches!(msg, Message::Close(_)) {
            break;
        }
    }
    send_task.abort();
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let cfg = Arc::new(AppConfig::from_env());

    match open_db(&cfg.db_path).and_then(|c| ensure_tables(&c)) {
        Ok(_) => info!("SQLite WAL ready at {}", cfg.db_path),
        Err(e) => warn!("SQLite init warning: {}", e),
    }

    let http = reqwest::Client::new();
    let (ws_tx, _) = broadcast::channel::<String>(128);

    // Spawn background workers: n8n Outbox dispatcher & daytime signal-lost watchdog
    tokio::spawn(run_outbox_dispatcher(cfg.clone(), http.clone()));
    tokio::spawn(run_stale_watchdog(cfg.clone(), http.clone()));

    let state = Arc::new(AppState {
        cfg: cfg.clone(),
        http,
        ws_tx,
        last_ingest_ts: Mutex::new(HashMap::new()),
    });

    let app = Router::new()
        .route("/loc/healthz", get(healthz))
        .route("/healthz", get(healthz))
        .route("/loc/owntracks", post(ingest_owntracks))
        .route("/loc/overland", post(ingest_overland))
        .route("/loc/traccar", any(ingest_traccar))
        .route("/loc/ha", post(ingest_ha))
        .route("/loc/ws", get(ws_handler))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&cfg.listen_addr)
        .await
        .expect("failed to bind listener");
    info!("family-loc-core listening on {}", cfg.listen_addr);
    axum::serve(listener, app).await.expect("server error");
}
