#![allow(clippy::unwrap_used)]
use rs_salah::{Coordinates, qibla};

fn bearing(lat: f64, lon: f64) -> f64 {
    qibla(&Coordinates::new(lat, lon).unwrap())
        .unwrap()
        .bearing_deg
}

// Expected values: independent great-circle initial-bearing calculation using the
// Movable Type "Calculate distance, bearing" formula
// (theta = atan2(sin dL cos p2, cos p1 sin p2 - sin p1 cos p2 cos dL)) toward 21.4225 N 39.8262 E.
#[test]
fn qibla_known() {
    for (name, lat, lon, want) in [
        ("Tunis", 36.8065, 10.1815, 112.66573788588619),
        ("London", 51.5074, -0.1278, 118.98721949633443),
        ("New York", 40.7128, -74.0060, 58.48170103788368),
        ("Jakarta", -6.2088, 106.8456, 295.1517362622441),
    ] {
        let got = bearing(lat, lon);
        assert!((got - want).abs() <= 0.3, "{name}: {got} vs {want}");
    }
    let q = qibla(&Coordinates::new(36.8065, 10.1815).unwrap()).unwrap();
    assert!((q.distance_km - 3_460.0).abs() < 150.0, "{}", q.distance_km);
}

#[test]
fn qibla_edges() {
    assert!(qibla(&Coordinates::new(21.4225, 39.8262).unwrap()).is_none());
    let near = qibla(&Coordinates::new(21.4235, 39.8262).unwrap()).unwrap();
    assert!(near.bearing_deg.is_finite() && (0.0..360.0).contains(&near.bearing_deg));
    assert_eq!(bearing(-21.4225, -140.1738), 0.0);
}
