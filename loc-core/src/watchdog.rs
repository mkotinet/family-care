use crate::config::{now_kst, parse_kst_str, AppConfig};
use crate::db::{
    enqueue_outbox, get_member_info, load_children_snapshots, load_guard_state, open_db,
    save_guard_state,
};
use crate::outbox::build_n8n_event_payload;
use chrono::Timelike;
use serde_json::json;
use std::sync::Arc;
use tracing::{info, warn};

/// Returns true during daytime monitoring hours (08:00 ~ 22:30 KST).
pub fn is_daytime_kst(hour: u32, minute: u32) -> bool {
    let mins = hour * 60 + minute;
    mins >= 8 * 60 && mins <= 22 * 60 + 30
}

pub async fn run_stale_watchdog(cfg: Arc<AppConfig>, http: reqwest::Client) {
    let mut ticker = tokio::time::interval(std::time::Duration::from_secs(60));
    loop {
        ticker.tick().await;
        let now_dt = now_kst();
        if !is_daytime_kst(now_dt.hour(), now_dt.minute()) {
            continue;
        }
        let now_str = now_dt.format("%Y-%m-%d %H:%M:%S").to_string();

        let conn = match open_db(&cfg.db_path) {
            Ok(c) => c,
            Err(e) => {
                warn!("watchdog db open error: {}", e);
                continue;
            }
        };

        let children = match load_children_snapshots(&conn) {
            Ok(c) => c,
            Err(e) => {
                warn!("watchdog snapshot error: {}", e);
                continue;
            }
        };

        for child in children {
            // Skip children who have never sent a real GPS fix yet
            let Some(ref updated_at) = child.updated_at else {
                continue;
            };
            if updated_at.starts_with("2026-11-21T") {
                continue;
            }
            // Skip when child is safely at Home (place_id == 1)
            if child.current_place_id == Some(1) {
                continue;
            }
            let Some(last_dt) = parse_kst_str(updated_at) else {
                continue;
            };
            let stale_mins = (now_dt - last_dt).num_minutes();
            if stale_mins < cfg.stale_alert_minutes {
                continue;
            }

            // Cooldown: at most 1 stale alert every 120 minutes
            let cooldown_elapsed = child
                .last_stale_alert_at
                .as_deref()
                .and_then(parse_kst_str)
                .map(|prev| (now_dt - prev).num_minutes())
                .unwrap_or(9999);
            if cooldown_elapsed < 120 {
                continue;
            }

            if let Ok(mut gs) = load_guard_state(&conn, &child.username) {
                gs.last_stale_alert_at = Some(now_str.clone());
                let _ = save_guard_state(&conn, &gs, &now_str);
            }

            if let Ok(member) = get_member_info(&conn, &child.username) {
                let payload = build_n8n_event_payload(
                    &cfg,
                    "SIGNAL_LOST",
                    &member,
                    child.current_place_id,
                    child.current_place_name.as_deref(),
                    Some("⚠️"),
                    None,
                    child.latitude,
                    child.longitude,
                    None,
                    child.address.as_deref().or(child.landmark.as_deref()),
                    "WATCHDOG",
                    child.battery_level,
                    false,
                    Some(stale_mins),
                    &now_str,
                );
                let _ = enqueue_outbox(&conn, "SIGNAL_LOST", &child.username, &payload.to_string(), &now_str);
                info!("enqueued SIGNAL_LOST for {} ({}m stale)", child.username, stale_mins);

                // Notify Python for family chat + VAPID web push
                let py_url = cfg.python_internal_url.clone();
                let py_secret = cfg.internal_sync_secret.clone();
                let http_c = http.clone();
                let py_body = json!({
                    "username": child.username,
                    "lat": child.latitude,
                    "lon": child.longitude,
                    "event_type": "SIGNAL_LOST",
                    "battery": child.battery_level,
                    "stale_minutes": stale_mins,
                });
                tokio::spawn(async move {
                    let mut req = http_c
                        .post(py_url)
                        .timeout(std::time::Duration::from_secs(4))
                        .json(&py_body);
                    if !py_secret.is_empty() {
                        req = req.header("X-Internal-Secret", py_secret);
                    }
                    let _ = req.send().await;
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_daytime_window() {
        assert!(!is_daytime_kst(7, 59));
        assert!(is_daytime_kst(8, 0));
        assert!(is_daytime_kst(15, 30));
        assert!(is_daytime_kst(22, 30));
        assert!(!is_daytime_kst(22, 31));
        assert!(!is_daytime_kst(2, 0));
    }
}
