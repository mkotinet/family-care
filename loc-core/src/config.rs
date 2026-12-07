use chrono::{DateTime, NaiveDateTime, TimeZone};
use chrono_tz::Asia::Seoul;
use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub listen_addr: String,
    pub db_path: String,
    pub public_base_url: String,
    pub python_internal_url: String,
    pub internal_sync_secret: String,
    pub n8n_webhook_url: String,
    pub n8n_webhook_secret: String,
    pub stale_alert_minutes: i64,
    pub battery_warn_pct: i32,
    pub battery_crit_pct: i32,
    pub hysteresis_exit_buffer_m: f64,
    pub max_accuracy_for_geofence_m: f64,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            listen_addr: env::var("LISTEN_ADDR").unwrap_or_else(|_| "0.0.0.0:8091".to_string()),
            db_path: env::var("DB_PATH").unwrap_or_else(|_| "/app/data/family_care.db".to_string()),
            public_base_url: env::var("PUBLIC_BASE_URL")
                .unwrap_or_else(|_| "https://family.danminlove.com".to_string())
                .trim_end_matches('/')
                .to_string(),
            python_internal_url: env::var("PYTHON_INTERNAL_URL")
                .unwrap_or_else(|_| "http://family-care-app:8000/internal/location-enriched".to_string()),
            internal_sync_secret: env::var("INTERNAL_SYNC_SECRET").unwrap_or_default(),
            n8n_webhook_url: env::var("N8N_WEBHOOK_URL")
                .unwrap_or_else(|_| "http://n8n:5678/webhook/family-location-event".to_string()),
            n8n_webhook_secret: env::var("N8N_WEBHOOK_SECRET").unwrap_or_default(),
            stale_alert_minutes: env::var("STALE_ALERT_MINUTES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(60),
            battery_warn_pct: env::var("BATTERY_WARN_PCT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(20),
            battery_crit_pct: env::var("BATTERY_CRIT_PCT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(10),
            hysteresis_exit_buffer_m: env::var("HYSTERESIS_EXIT_BUFFER_M")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(60.0),
            max_accuracy_for_geofence_m: env::var("MAX_ACC_FOR_GEOFENCE_M")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(120.0),
        }
    }
}

pub fn now_kst() -> DateTime<chrono_tz::Tz> {
    chrono::Utc::now().with_timezone(&Seoul)
}

pub fn now_kst_str() -> String {
    now_kst().format("%Y-%m-%d %H:%M:%S").to_string()
}

pub fn parse_kst_str(raw: &str) -> Option<DateTime<chrono_tz::Tz>> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Some(dt.with_timezone(&Seoul));
    }
    let slice = if trimmed.len() >= 19 { &trimmed[..19] } else { trimmed };
    if let Ok(naive) = NaiveDateTime::parse_from_str(slice, "%Y-%m-%d %H:%M:%S") {
        return Seoul.from_local_datetime(&naive).single();
    }
    if let Ok(naive) = NaiveDateTime::parse_from_str(slice, "%Y-%m-%dT%H:%M:%S") {
        return Seoul.from_local_datetime(&naive).single();
    }
    None
}
