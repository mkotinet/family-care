use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedFix {
    pub provider: String, // "OWNTRACKS" | "OVERLAND" | "TRACCAR" | "HA"
    pub lat: f64,
    pub lon: f64,
    pub accuracy: f64,
    pub speed_mps: f64,
    pub battery: Option<i32>,
    pub is_charging: bool,
    pub is_moving: bool,
}

fn clamp_battery(v: f64) -> i32 {
    if v > 0.0 && v <= 1.0 {
        (v * 100.0).round() as i32
    } else {
        v.round().clamp(0.0, 100.0) as i32
    }
}

/// Parses OwnTracks HTTP JSON payload (`_type == "location"` or `"transition"`).
pub fn parse_owntracks(body: &Value) -> Option<NormalizedFix> {
    let msg_type = body.get("_type").and_then(|v| v.as_str()).unwrap_or("location");
    if msg_type != "location" && msg_type != "transition" {
        return None;
    }
    let lat = body.get("lat").and_then(|v| v.as_f64())?;
    let lon = body.get("lon").and_then(|v| v.as_f64())?;
    let acc = body.get("acc").and_then(|v| v.as_f64()).unwrap_or(15.0).max(1.0);
    // OwnTracks `vel` is in km/h
    let vel_kmh = body.get("vel").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0);
    let speed_mps = vel_kmh / 3.6;
    let battery = body.get("batt").and_then(|v| v.as_f64()).map(clamp_battery);
    // OwnTracks `bs`: 1=unplugged, 2=charging, 3=full
    let bs = body.get("bs").and_then(|v| v.as_i64()).unwrap_or(0);
    let is_charging = bs == 2 || bs == 3;
    let is_moving = speed_mps >= 0.8;
    Some(NormalizedFix {
        provider: "OWNTRACKS".to_string(),
        lat,
        lon,
        accuracy: acc,
        speed_mps,
        battery,
        is_charging,
        is_moving,
    })
}

/// Parses Overland iOS GeoJSON batch (`{ "locations": [ ... ] }`), returning the freshest valid fixes in chronological order.
pub fn parse_overland(body: &Value) -> Vec<NormalizedFix> {
    let mut out = Vec::new();
    let Some(arr) = body.get("locations").and_then(|v| v.as_array()) else {
        return out;
    };
    for item in arr {
        let coords = item
            .get("geometry")
            .and_then(|g| g.get("coordinates"))
            .and_then(|c| c.as_array());
        let Some(c) = coords else { continue };
        if c.len() < 2 {
            continue;
        }
        let (Some(lon), Some(lat)) = (c[0].as_f64(), c[1].as_f64()) else {
            continue;
        };
        let props = item.get("properties").unwrap_or(&Value::Null);
        let acc = props
            .get("horizontal_accuracy")
            .and_then(|v| v.as_f64())
            .unwrap_or(15.0)
            .max(1.0);
        let speed_mps = props.get("speed").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0);
        let battery = props
            .get("battery_level")
            .and_then(|v| v.as_f64())
            .filter(|v| *v >= 0.0)
            .map(clamp_battery);
        let bstate = props.get("battery_state").and_then(|v| v.as_str()).unwrap_or("");
        let is_charging = bstate.eq_ignore_ascii_case("charging") || bstate.eq_ignore_ascii_case("full");
        let is_moving = speed_mps >= 0.8;
        out.push(NormalizedFix {
            provider: "OVERLAND".to_string(),
            lat,
            lon,
            accuracy: acc,
            speed_mps,
            battery,
            is_charging,
            is_moving,
        });
    }
    out
}

/// Parses Traccar OsmAnd query/JSON or Traccar Event Forwarding JSON.
pub fn parse_traccar(
    query_lat: Option<f64>,
    query_lon: Option<f64>,
    query_acc: Option<f64>,
    query_batt: Option<f64>,
    query_speed: Option<f64>,
    body: Option<&Value>,
) -> Option<NormalizedFix> {
    let pos = body
        .and_then(|b| b.get("position"))
        .or(body);
    let lat = query_lat
        .or_else(|| pos.and_then(|p| p.get("latitude").or_else(|| p.get("lat"))).and_then(|v| v.as_f64()))?;
    let lon = query_lon
        .or_else(|| pos.and_then(|p| p.get("longitude").or_else(|| p.get("lon"))).and_then(|v| v.as_f64()))?;
    let acc = query_acc
        .or_else(|| pos.and_then(|p| p.get("accuracy").or_else(|| p.get("acc"))).and_then(|v| v.as_f64()))
        .unwrap_or(15.0)
        .max(1.0);
    let attrs = pos.and_then(|p| p.get("attributes"));
    let battery = query_batt
        .or_else(|| attrs.and_then(|a| a.get("batteryLevel")).and_then(|v| v.as_f64()))
        .or_else(|| pos.and_then(|p| p.get("batt").or_else(|| p.get("battery"))).and_then(|v| v.as_f64()))
        .map(clamp_battery);
    let is_charging = attrs
        .and_then(|a| a.get("charge"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let speed_mps = query_speed
        .or_else(|| pos.and_then(|p| p.get("speed")).and_then(|v| v.as_f64()))
        .unwrap_or(0.0)
        .max(0.0);
    Some(NormalizedFix {
        provider: "TRACCAR".to_string(),
        lat,
        lon,
        accuracy: acc,
        speed_mps,
        battery,
        is_charging,
        is_moving: speed_mps >= 0.8,
    })
}

/// Parses Home Assistant Webhook JSON payload.
pub fn parse_home_assistant(body: &Value) -> Option<NormalizedFix> {
    let lat = body.get("latitude").or_else(|| body.get("lat")).and_then(|v| v.as_f64())?;
    let lon = body.get("longitude").or_else(|| body.get("lon")).and_then(|v| v.as_f64())?;
    let acc = body.get("gps_accuracy").or_else(|| body.get("accuracy")).and_then(|v| v.as_f64()).unwrap_or(15.0).max(1.0);
    let battery = body.get("battery_level").or_else(|| body.get("battery")).and_then(|v| v.as_f64()).map(clamp_battery);
    let is_charging = body.get("is_charging").and_then(|v| v.as_bool()).unwrap_or(false);
    let speed_mps = body.get("speed").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0);
    Some(NormalizedFix {
        provider: "HA".to_string(),
        lat,
        lon,
        accuracy: acc,
        speed_mps,
        battery,
        is_charging,
        is_moving: speed_mps >= 0.8,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_owntracks_location() {
        let payload = json!({
            "_type": "location",
            "lat": 37.653412,
            "lon": 127.244123,
            "acc": 12,
            "batt": 42,
            "bs": 2,
            "vel": 36
        });
        let fix = parse_owntracks(&payload).expect("should parse");
        assert_eq!(fix.provider, "OWNTRACKS");
        assert_eq!(fix.battery, Some(42));
        assert!(fix.is_charging);
        assert!((fix.speed_mps - 10.0).abs() < 0.01);
        assert!(fix.is_moving);
    }

    #[test]
    fn test_parse_overland_batch() {
        let payload = json!({
            "locations": [
                {
                    "type": "Feature",
                    "geometry": { "type": "Point", "coordinates": [127.236018, 37.643421] },
                    "properties": {
                        "horizontal_accuracy": 10.5,
                        "speed": 1.5,
                        "battery_level": 0.18,
                        "battery_state": "unplugged"
                    }
                }
            ]
        });
        let fixes = parse_overland(&payload);
        assert_eq!(fixes.len(), 1);
        assert_eq!(fixes[0].battery, Some(18));
        assert!(!fixes[0].is_charging);
        assert!((fixes[0].lat - 37.643421).abs() < 1e-6);
    }
}
