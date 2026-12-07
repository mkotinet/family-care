use crate::config::parse_kst_str;
use crate::db::{FamilyPlace, GuardState};
use chrono::DateTime;
use chrono_tz::Tz;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceTransition {
    None,
    Entered {
        place_id: i64,
        place_name: String,
        place_icon: String,
        prev_place_name: Option<String>,
    },
    Exited {
        prev_place_id: i64,
        prev_place_name: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatteryAlert {
    None,
    Low(i32),      // <= 20%
    Critical(i32), // <= 10%
}

pub fn haversine_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6_371_000.0_f64;
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    r * c
}

/// Computes a human-friendly Korean landmark label from places (home is id=1 or first place).
pub fn compute_landmark(lat: f64, lon: f64, places: &[FamilyPlace]) -> String {
    for p in places {
        let dist = haversine_m(lat, lon, p.latitude, p.longitude);
        if dist <= p.radius {
            return format!("{} 안심구역 (반경 {}m)", p.name, dist.round() as i64);
        }
    }
    if let Some(home) = places.iter().find(|p| p.id == 1).or_else(|| places.first()) {
        let home_dist = haversine_m(lat, lon, home.latitude, home.longitude);
        if home_dist < 800.0 {
            return format!("집 인근 ({}m)", home_dist.round() as i64);
        }
        return format!("외출 중 (집에서 {:.1}km)", home_dist / 1000.0);
    }
    "위치 확인 중".to_string()
}

/// Evaluates geofence state with hysteresis (entry radius = R, exit radius = R + exit_buffer_m)
/// and confirmation hits (2 consecutive hits, or immediate 1 hit when accuracy <= 25m).
pub fn evaluate_geofence(
    state: &mut GuardState,
    lat: f64,
    lon: f64,
    accuracy_m: f64,
    places: &[FamilyPlace],
    exit_buffer_m: f64,
    max_accuracy_m: f64,
    now_kst: &str,
) -> PlaceTransition {
    if accuracy_m > max_accuracy_m {
        // Noisy cell-tower jump: keep current state unchanged
        return PlaceTransition::None;
    }

    // 1. Check if still inside current place WITH exit hysteresis buffer
    if let Some(cur_id) = state.current_place_id {
        if let Some(cur_place) = places.iter().find(|p| p.id == cur_id) {
            let dist_cur = haversine_m(lat, lon, cur_place.latitude, cur_place.longitude);
            if dist_cur <= cur_place.radius + exit_buffer_m {
                state.candidate_place_id = None;
                state.candidate_hits = 0;
                return PlaceTransition::None;
            }
        }
    }

    // 2. Find closest matching place inside strict entry radius R
    let matched_place = places
        .iter()
        .filter_map(|p| {
            let d = haversine_m(lat, lon, p.latitude, p.longitude);
            if d <= p.radius {
                Some((p, d))
            } else {
                None
            }
        })
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(p, _)| p);

    let target_id = matched_place.map(|p| p.id);

    // First-ever fix initialization (no alert storm on cold boot!)
    if state.last_transition_at.is_none() && state.current_place_id.is_none() {
        if let Some(p) = matched_place {
            state.current_place_id = Some(p.id);
            state.current_place_name = Some(p.name.clone());
        }
        state.last_transition_at = Some(now_kst.to_string());
        state.candidate_place_id = None;
        state.candidate_hits = 0;
        return PlaceTransition::None;
    }

    if target_id == state.current_place_id {
        state.candidate_place_id = None;
        state.candidate_hits = 0;
        return PlaceTransition::None;
    }

    // 3. Confirmation hits: high-accuracy GPS (<= 25m) confirms immediately; otherwise require 2 hits
    let required_hits = if accuracy_m <= 25.0 { 1 } else { 2 };
    if state.candidate_place_id == target_id {
        state.candidate_hits += 1;
    } else {
        state.candidate_place_id = target_id;
        state.candidate_hits = 1;
    }

    if state.candidate_hits < required_hits {
        return PlaceTransition::None;
    }

    // 4. Commit transition!
    let prev_id = state.current_place_id;
    let prev_name = state.current_place_name.clone();
    state.candidate_place_id = None;
    state.candidate_hits = 0;
    state.last_transition_at = Some(now_kst.to_string());

    if let Some(p) = matched_place {
        state.current_place_id = Some(p.id);
        state.current_place_name = Some(p.name.clone());
        PlaceTransition::Entered {
            place_id: p.id,
            place_name: p.name.clone(),
            place_icon: p.icon.clone(),
            prev_place_name: prev_name,
        }
    } else {
        state.current_place_id = None;
        state.current_place_name = None;
        if let (Some(pid), Some(pname)) = (prev_id, prev_name) {
            PlaceTransition::Exited {
                prev_place_id: pid,
                prev_place_name: pname,
            }
        } else {
            PlaceTransition::None
        }
    }
}

/// Evaluates battery low/critical alert with cooldown & charging reset.
pub fn evaluate_battery(
    state: &mut GuardState,
    battery: Option<i32>,
    is_charging: bool,
    warn_pct: i32,
    crit_pct: i32,
    now_dt: DateTime<Tz>,
    now_kst: &str,
) -> BatteryAlert {
    let Some(pct) = battery else {
        return BatteryAlert::None;
    };
    if is_charging || pct >= warn_pct + 5 {
        state.last_battery_alert_level = None;
        return BatteryAlert::None;
    }

    let elapsed_min = state
        .last_battery_alert_at
        .as_deref()
        .and_then(parse_kst_str)
        .map(|prev| (now_dt - prev).num_minutes())
        .unwrap_or(9999);

    if pct <= crit_pct {
        let should_fire = state.last_battery_alert_level != Some(crit_pct) || elapsed_min >= 90;
        if should_fire {
            state.last_battery_alert_level = Some(crit_pct);
            state.last_battery_alert_at = Some(now_kst.to_string());
            return BatteryAlert::Critical(pct);
        }
    } else if pct <= warn_pct {
        let should_fire = state.last_battery_alert_level.is_none() || elapsed_min >= 180;
        if should_fire {
            state.last_battery_alert_level = Some(warn_pct);
            state.last_battery_alert_at = Some(now_kst.to_string());
            return BatteryAlert::Low(pct);
        }
    }

    BatteryAlert::None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::now_kst;

    fn sample_places() -> Vec<FamilyPlace> {
        vec![
            FamilyPlace {
                id: 1,
                name: "집 (평내마젤란21)".to_string(),
                icon: "🏡".to_string(),
                latitude: 37.643421,
                longitude: 127.236018,
                radius: 250.0,
            },
            FamilyPlace {
                id: 2,
                name: "평내호평역 & 학원가".to_string(),
                icon: "🏫".to_string(),
                latitude: 37.653412,
                longitude: 127.244123,
                radius: 350.0,
            },
        ]
    }

    #[test]
    fn test_hysteresis_blocks_boundary_pingpong() {
        let places = sample_places();
        let mut st = GuardState {
            username: "도비사랑녀".to_string(),
            ..Default::default()
        };
        // Cold boot inside home -> initializes quietly without spurious alert
        let t0 = evaluate_geofence(&mut st, 37.643421, 127.236018, 12.0, &places, 60.0, 120.0, "2026-12-07 08:00:00");
        assert_eq!(t0, PlaceTransition::None);
        assert_eq!(st.current_place_id, Some(1));

        // 270m away from home (outside 250m R, but INSIDE 250+60=310m hysteresis buffer) -> NO EXIT!
        let t1 = evaluate_geofence(&mut st, 37.64585, 127.236018, 15.0, &places, 60.0, 120.0, "2026-12-07 08:02:00");
        assert_eq!(t1, PlaceTransition::None);
        assert_eq!(st.current_place_id, Some(1));

        // Noisy cell jump (accuracy 250m) -> ignored!
        let t_noise = evaluate_geofence(&mut st, 37.653412, 127.244123, 250.0, &places, 60.0, 120.0, "2026-12-07 08:03:00");
        assert_eq!(t_noise, PlaceTransition::None);
        assert_eq!(st.current_place_id, Some(1));

        // Clearly outside (>400m) with good accuracy -> Exited!
        let t2 = evaluate_geofence(&mut st, 37.6480, 127.236018, 15.0, &places, 60.0, 120.0, "2026-12-07 08:05:00");
        assert_eq!(
            t2,
            PlaceTransition::Exited {
                prev_place_id: 1,
                prev_place_name: "집 (평내마젤란21)".to_string(),
            }
        );

        // Arrived at Academy with 40m accuracy -> needs 2 hits
        let t3 = evaluate_geofence(&mut st, 37.653412, 127.244123, 40.0, &places, 60.0, 120.0, "2026-12-07 08:15:00");
        assert_eq!(t3, PlaceTransition::None);
        let t4 = evaluate_geofence(&mut st, 37.653412, 127.244123, 40.0, &places, 60.0, 120.0, "2026-12-07 08:16:00");
        assert!(matches!(t4, PlaceTransition::Entered { place_id: 2, .. }));
    }

    #[test]
    fn test_battery_alert_levels_and_reset() {
        let mut st = GuardState {
            username: "미니미니채".to_string(),
            ..Default::default()
        };
        let dt = now_kst();
        let ts = dt.format("%Y-%m-%d %H:%M:%S").to_string();

        // 20% -> Low fires once
        assert_eq!(evaluate_battery(&mut st, Some(19), false, 20, 10, dt, &ts), BatteryAlert::Low(19));
        // Repeated 18% immediately -> suppressed by cooldown
        assert_eq!(evaluate_battery(&mut st, Some(18), false, 20, 10, dt, &ts), BatteryAlert::None);
        // Drops to 9% -> Critical escalates immediately!
        assert_eq!(evaluate_battery(&mut st, Some(9), false, 20, 10, dt, &ts), BatteryAlert::Critical(9));
        // Charging -> resets alert state
        assert_eq!(evaluate_battery(&mut st, Some(12), true, 20, 10, dt, &ts), BatteryAlert::None);
        assert_eq!(st.last_battery_alert_level, None);
    }
}
