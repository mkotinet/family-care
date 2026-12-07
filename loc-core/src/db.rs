use rusqlite::{params, Connection, OptionalExtension, Result};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FamilyPlace {
    pub id: i64,
    pub name: String,
    pub icon: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberInfo {
    pub username: String,
    pub name: String,
    pub role_title: String,
    pub role_type: String,
    pub avatar: String,
}

#[derive(Debug, Clone, Default)]
pub struct GuardState {
    pub username: String,
    pub current_place_id: Option<i64>,
    pub current_place_name: Option<String>,
    pub candidate_place_id: Option<i64>,
    pub candidate_hits: i32,
    pub last_transition_at: Option<String>,
    pub last_battery_alert_level: Option<i32>,
    pub last_battery_alert_at: Option<String>,
    pub last_stale_alert_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct OutboxRow {
    pub id: i64,
    pub event_type: String,
    pub username: String,
    pub payload_json: String,
    pub retry_count: i32,
}

#[derive(Debug, Clone)]
pub struct ChildLocationSnapshot {
    pub username: String,
    pub name: String,
    pub role_title: String,
    pub avatar: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub address: Option<String>,
    pub landmark: Option<String>,
    pub battery_level: Option<i32>,
    pub updated_at: Option<String>,
    pub current_place_id: Option<i64>,
    pub current_place_name: Option<String>,
    pub last_stale_alert_at: Option<String>,
}

pub fn open_db(path: &str) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.busy_timeout(Duration::from_millis(15_000))?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        ",
    )?;
    Ok(conn)
}

pub fn ensure_tables(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS location_guard_state (
            username TEXT PRIMARY KEY,
            current_place_id INTEGER,
            current_place_name TEXT,
            candidate_place_id INTEGER,
            candidate_hits INTEGER DEFAULT 0,
            last_transition_at TEXT,
            last_battery_alert_level INTEGER,
            last_battery_alert_at TEXT,
            last_stale_alert_at TEXT,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS n8n_event_outbox (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            event_type TEXT NOT NULL,
            username TEXT NOT NULL,
            payload_json TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'PENDING',
            retry_count INTEGER NOT NULL DEFAULT 0,
            next_retry_at TEXT NOT NULL,
            created_at TEXT NOT NULL,
            sent_at TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_outbox_pending ON n8n_event_outbox(status, next_retry_at);

        CREATE TABLE IF NOT EXISTS device_bindings (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL,
            provider TEXT NOT NULL,
            device_identifier TEXT NOT NULL,
            api_secret TEXT NOT NULL,
            enabled INTEGER DEFAULT 1,
            created_at TEXT NOT NULL,
            UNIQUE(provider, device_identifier)
        );
        ",
    )?;
    let _ = conn.execute("ALTER TABLE user_locations ADD COLUMN is_charging INTEGER DEFAULT 0", []);
    Ok(())
}

pub fn verify_api_key(conn: &Connection, api_key: &str, now_kst: &str) -> Result<Option<String>> {
    let clean = api_key.trim();
    if clean.is_empty() {
        return Ok(None);
    }
    let user: Option<String> = conn
        .query_row(
            "SELECT username FROM shortcut_keys WHERE api_key = ?",
            params![clean],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(ref u) = user {
        let _ = conn.execute(
            "UPDATE shortcut_keys SET last_used_at = ? WHERE username = ?",
            params![now_kst, u],
        );
        return Ok(Some(u.clone()));
    }
    let bound: Option<String> = conn
        .query_row(
            "SELECT username FROM device_bindings WHERE api_secret = ? AND enabled = 1",
            params![clean],
            |r| r.get(0),
        )
        .optional()?;
    Ok(bound)
}

pub fn verify_user_token(conn: &Connection, token: &str) -> Result<Option<String>> {
    let clean = token.trim();
    if clean.is_empty() {
        return Ok(None);
    }
    conn.query_row(
        "SELECT username FROM user_tokens WHERE token = ?",
        params![clean],
        |r| r.get(0),
    )
    .optional()
}

pub fn get_member_info(conn: &Connection, username: &str) -> Result<MemberInfo> {
    let row = conn
        .query_row(
            "SELECT username, name, role_title, role_type, avatar FROM users WHERE username = ?",
            params![username],
            |r| {
                Ok(MemberInfo {
                    username: r.get(0)?,
                    name: r.get(1)?,
                    role_title: r.get(2)?,
                    role_type: r.get(3)?,
                    avatar: r.get(4)?,
                })
            },
        )
        .optional()?;
    Ok(row.unwrap_or_else(|| MemberInfo {
        username: username.to_string(),
        name: username.to_string(),
        role_title: username.to_string(),
        role_type: "CHILD".to_string(),
        avatar: "📍".to_string(),
    }))
}

pub fn load_family_places(conn: &Connection) -> Result<Vec<FamilyPlace>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, icon, latitude, longitude, radius FROM family_places ORDER BY id ASC",
    )?;
    let iter = stmt.query_map([], |r| {
        Ok(FamilyPlace {
            id: r.get(0)?,
            name: r.get(1)?,
            icon: r.get::<_, Option<String>>(2)?.unwrap_or_else(|| "📍".to_string()),
            latitude: r.get(3)?,
            longitude: r.get(4)?,
            radius: r.get::<_, Option<f64>>(5)?.unwrap_or(250.0),
        })
    })?;
    let mut out = Vec::new();
    for item in iter {
        out.push(item?);
    }
    Ok(out)
}

pub fn load_guard_state(conn: &Connection, username: &str) -> Result<GuardState> {
    let row = conn
        .query_row(
            "SELECT username, current_place_id, current_place_name, candidate_place_id, candidate_hits,
                    last_transition_at, last_battery_alert_level, last_battery_alert_at, last_stale_alert_at
             FROM location_guard_state WHERE username = ?",
            params![username],
            |r| {
                Ok(GuardState {
                    username: r.get(0)?,
                    current_place_id: r.get(1)?,
                    current_place_name: r.get(2)?,
                    candidate_place_id: r.get(3)?,
                    candidate_hits: r.get::<_, Option<i32>>(4)?.unwrap_or(0),
                    last_transition_at: r.get(5)?,
                    last_battery_alert_level: r.get(6)?,
                    last_battery_alert_at: r.get(7)?,
                    last_stale_alert_at: r.get(8)?,
                })
            },
        )
        .optional()?;
    Ok(row.unwrap_or_else(|| GuardState {
        username: username.to_string(),
        ..Default::default()
    }))
}

pub fn save_guard_state(conn: &Connection, state: &GuardState, now_kst: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO location_guard_state (
            username, current_place_id, current_place_name, candidate_place_id, candidate_hits,
            last_transition_at, last_battery_alert_level, last_battery_alert_at, last_stale_alert_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
        ON CONFLICT(username) DO UPDATE SET
            current_place_id = excluded.current_place_id,
            current_place_name = excluded.current_place_name,
            candidate_place_id = excluded.candidate_place_id,
            candidate_hits = excluded.candidate_hits,
            last_transition_at = excluded.last_transition_at,
            last_battery_alert_level = excluded.last_battery_alert_level,
            last_battery_alert_at = excluded.last_battery_alert_at,
            last_stale_alert_at = excluded.last_stale_alert_at,
            updated_at = excluded.updated_at",
        params![
            state.username,
            state.current_place_id,
            state.current_place_name,
            state.candidate_place_id,
            state.candidate_hits,
            state.last_transition_at,
            state.last_battery_alert_level,
            state.last_battery_alert_at,
            state.last_stale_alert_at,
            now_kst,
        ],
    )?;
    Ok(())
}

pub fn upsert_location_and_history(
    conn: &Connection,
    username: &str,
    lat: f64,
    lon: f64,
    accuracy: f64,
    landmark: &str,
    battery: i32,
    is_charging: bool,
    is_moving: bool,
    speed_mps: f64,
    provider: &str,
    now_kst: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO user_locations (
            username, latitude, longitude, accuracy, address, landmark,
            battery_level, is_moving, is_manual, source, gps_permission, speed, is_charging, updated_at
        ) VALUES (?1, ?2, ?3, ?4, '주소 확인 중', ?5, ?6, ?7, 0, ?8, 'GRANTED', ?9, ?10, ?11)
        ON CONFLICT(username) DO UPDATE SET
            latitude = excluded.latitude,
            longitude = excluded.longitude,
            accuracy = excluded.accuracy,
            landmark = excluded.landmark,
            battery_level = excluded.battery_level,
            is_moving = excluded.is_moving,
            is_manual = 0,
            source = excluded.source,
            gps_permission = 'GRANTED',
            speed = excluded.speed,
            is_charging = excluded.is_charging,
            updated_at = excluded.updated_at",
        params![
            username,
            lat,
            lon,
            accuracy,
            landmark,
            battery,
            if is_moving { 1 } else { 0 },
            provider,
            speed_mps,
            if is_charging { 1 } else { 0 },
            now_kst,
        ],
    )?;

    // Check last history row to avoid spam (record if >= 30m moved or >= 10min elapsed)
    let last_hist: Option<(f64, f64, String)> = conn
        .query_row(
            "SELECT latitude, longitude, created_at FROM location_history WHERE username = ? ORDER BY id DESC LIMIT 1",
            params![username],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;

    let should_insert = match last_hist {
        None => true,
        Some((prev_lat, prev_lon, prev_ts)) => {
            let dist = crate::geofence::haversine_m(lat, lon, prev_lat, prev_lon);
            let elapsed_s = match (crate::config::parse_kst_str(&prev_ts), crate::config::parse_kst_str(now_kst)) {
                (Some(a), Some(b)) => (b - a).num_seconds(),
                _ => 9999,
            };
            dist >= 30.0 || elapsed_s >= 600
        }
    };

    if should_insert {
        conn.execute(
            "INSERT INTO location_history (username, latitude, longitude, accuracy, address, landmark, battery_level, source, created_at)
             VALUES (?1, ?2, ?3, ?4, '주소 확인 중', ?5, ?6, ?7, ?8)",
            params![username, lat, lon, accuracy, landmark, battery, provider, now_kst],
        )?;
        conn.execute(
            "DELETE FROM location_history WHERE username = ?1 AND id NOT IN (
                SELECT id FROM location_history WHERE username = ?1 ORDER BY id DESC LIMIT 300
            )",
            params![username],
        )?;
    }

    let _ = conn.execute("DELETE FROM pending_pings WHERE target_username = ?", params![username]);
    Ok(())
}

pub fn enqueue_outbox(
    conn: &Connection,
    event_type: &str,
    username: &str,
    payload_json: &str,
    now_kst: &str,
) -> Result<i64> {
    conn.execute(
        "INSERT INTO n8n_event_outbox (event_type, username, payload_json, status, retry_count, next_retry_at, created_at)
         VALUES (?1, ?2, ?3, 'PENDING', 0, ?4, ?4)",
        params![event_type, username, payload_json, now_kst],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn fetch_due_outbox(conn: &Connection, now_kst: &str, limit: i64) -> Result<Vec<OutboxRow>> {
    let mut stmt = conn.prepare(
        "SELECT id, event_type, username, payload_json, retry_count
         FROM n8n_event_outbox
         WHERE status = 'PENDING' AND next_retry_at <= ?1
         ORDER BY id ASC LIMIT ?2",
    )?;
    let iter = stmt.query_map(params![now_kst, limit], |r| {
        Ok(OutboxRow {
            id: r.get(0)?,
            event_type: r.get(1)?,
            username: r.get(2)?,
            payload_json: r.get(3)?,
            retry_count: r.get(4)?,
        })
    })?;
    let mut rows = Vec::new();
    for item in iter {
        rows.push(item?);
    }
    Ok(rows)
}

pub fn mark_outbox_sent(conn: &Connection, id: i64, now_kst: &str) -> Result<()> {
    conn.execute(
        "UPDATE n8n_event_outbox SET status = 'SENT', sent_at = ?2 WHERE id = ?1",
        params![id, now_kst],
    )?;
    // Keep last 500 outbox records
    let _ = conn.execute(
        "DELETE FROM n8n_event_outbox WHERE id NOT IN (SELECT id FROM n8n_event_outbox ORDER BY id DESC LIMIT 500)",
        [],
    );
    Ok(())
}

pub fn mark_outbox_retry(
    conn: &Connection,
    id: i64,
    new_retry_count: i32,
    next_retry_at: &str,
    failed: bool,
) -> Result<()> {
    let status = if failed { "FAILED" } else { "PENDING" };
    conn.execute(
        "UPDATE n8n_event_outbox SET status = ?2, retry_count = ?3, next_retry_at = ?4 WHERE id = ?1",
        params![id, status, new_retry_count, next_retry_at],
    )?;
    Ok(())
}

pub fn load_children_snapshots(conn: &Connection) -> Result<Vec<ChildLocationSnapshot>> {
    let mut stmt = conn.prepare(
        "SELECT u.username, u.name, u.role_title, u.avatar,
                l.latitude, l.longitude, l.address, l.landmark, l.battery_level, l.updated_at,
                gs.current_place_id, gs.current_place_name, gs.last_stale_alert_at
         FROM users u
         LEFT JOIN user_locations l ON u.username = l.username
         LEFT JOIN location_guard_state gs ON u.username = gs.username
         WHERE u.role_type = 'CHILD'",
    )?;
    let iter = stmt.query_map([], |r| {
        Ok(ChildLocationSnapshot {
            username: r.get(0)?,
            name: r.get(1)?,
            role_title: r.get(2)?,
            avatar: r.get(3)?,
            latitude: r.get(4)?,
            longitude: r.get(5)?,
            address: r.get(6)?,
            landmark: r.get(7)?,
            battery_level: r.get(8)?,
            updated_at: r.get(9)?,
            current_place_id: r.get(10)?,
            current_place_name: r.get(11)?,
            last_stale_alert_at: r.get(12)?,
        })
    })?;
    let mut out = Vec::new();
    for item in iter {
        out.push(item?);
    }
    Ok(out)
}
