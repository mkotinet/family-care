use crate::config::{now_kst, now_kst_str, AppConfig};
use crate::db::{fetch_due_outbox, mark_outbox_retry, mark_outbox_sent, open_db, MemberInfo};
use chrono::Duration;
use serde_json::{json, Value};
use std::sync::Arc;
use tracing::{info, warn};

pub fn build_n8n_event_payload(
    cfg: &AppConfig,
    event_type: &str,
    member: &MemberInfo,
    place_id: Option<i64>,
    place_name: Option<&str>,
    place_icon: Option<&str>,
    prev_place_name: Option<&str>,
    lat: Option<f64>,
    lon: Option<f64>,
    accuracy_m: Option<f64>,
    address: Option<&str>,
    provider: &str,
    battery: Option<i32>,
    is_charging: bool,
    stale_minutes: Option<i64>,
    now_kst: &str,
) -> Value {
    let event_id = format!("evt_{}", uuid::Uuid::new_v4().simple());
    let kakao_url = match (lat, lon) {
        (Some(la), Some(lo)) => format!(
            "https://map.kakao.com/link/map/{},{:.6},{:.6}",
            member.role_title, la, lo
        ),
        _ => String::new(),
    };
    let family_url = format!("{}/?pwa=1&focus={}", cfg.public_base_url, member.username);

    json!({
        "event_id": event_id,
        "event_type": event_type,
        "occurred_at_kst": now_kst,
        "member": {
            "username": member.username,
            "name": member.name,
            "role_title": member.role_title,
            "role_type": member.role_type,
            "avatar": member.avatar,
        },
        "place": {
            "id": place_id,
            "name": place_name,
            "icon": place_icon.unwrap_or("📍"),
            "prev_name": prev_place_name,
        },
        "location": {
            "lat": lat,
            "lon": lon,
            "accuracy_m": accuracy_m,
            "address": address.unwrap_or("확인 중"),
            "kakao_map_url": kakao_url,
            "family_app_url": family_url,
        },
        "device": {
            "provider": provider,
            "battery": battery,
            "is_charging": is_charging,
            "stale_minutes": stale_minutes,
        }
    })
}

pub async fn run_outbox_dispatcher(cfg: Arc<AppConfig>, http: reqwest::Client) {
    let mut ticker = tokio::time::interval(std::time::Duration::from_secs(5));
    loop {
        ticker.tick().await;
        if cfg.n8n_webhook_url.trim().is_empty() {
            continue;
        }
        let now_str = now_kst_str();
        let rows = match open_db(&cfg.db_path).and_then(|c| fetch_due_outbox(&c, &now_str, 10)) {
            Ok(r) => r,
            Err(e) => {
                warn!("outbox fetch error: {}", e);
                continue;
            }
        };

        for row in rows {
            let mut req = http
                .post(&cfg.n8n_webhook_url)
                .header("Content-Type", "application/json")
                .timeout(std::time::Duration::from_secs(8))
                .body(row.payload_json.clone());

            if !cfg.n8n_webhook_secret.is_empty() {
                req = req.header("X-Family-Hook-Secret", &cfg.n8n_webhook_secret);
            }

            let ok = match req.send().await {
                Ok(resp) if resp.status().is_success() => true,
                Ok(resp) => {
                    warn!("n8n webhook non-2xx for outbox {}: HTTP {}", row.id, resp.status());
                    false
                }
                Err(e) => {
                    warn!("n8n webhook error for outbox {}: {}", row.id, e);
                    false
                }
            };

            let sent_now = now_kst();
            let sent_str = sent_now.format("%Y-%m-%d %H:%M:%S").to_string();
            if let Ok(conn) = open_db(&cfg.db_path) {
                if ok {
                    let _ = mark_outbox_sent(&conn, row.id, &sent_str);
                    info!("dispatched outbox {} ({} / {}) to n8n", row.id, row.event_type, row.username);
                } else {
                    let next_retry = row.retry_count + 1;
                    let failed = next_retry >= 5;
                    let backoff_secs = 15_i64 * (1_i64 << next_retry.min(4));
                    let next_at = (sent_now + Duration::seconds(backoff_secs))
                        .format("%Y-%m-%d %H:%M:%S")
                        .to_string();
                    let _ = mark_outbox_retry(&conn, row.id, next_retry, &next_at, failed);
                }
            }
        }
    }
}
