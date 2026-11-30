//! Direction and distance to the Kaaba.

use crate::coords::Coordinates;

const KAABA_LAT: f64 = 21.4225;
const KAABA_LON: f64 = 39.8262;
const EARTH_RADIUS_KM: f64 = 6371.0088;

/// Great-circle direction and distance to the Kaaba.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Qibla {
    /// Initial great-circle bearing in degrees clockwise from true north, in `[0, 360)`.
    pub bearing_deg: f64,
    /// Haversine distance in kilometres (mean Earth radius 6371.0088 km).
    pub distance_km: f64,
}

/// Qibla bearing and distance from `coords`.
///
/// Returns `None` within 1 m of the Kaaba, where no direction is defined.
/// At the exact antipode every direction is equally short, so the bearing is
/// reported as `0.0`.
#[must_use]
pub fn qibla(coords: &Coordinates) -> Option<Qibla> {
    let p1 = coords.latitude().to_radians();
    let p2 = KAABA_LAT.to_radians();
    let dl = (KAABA_LON - coords.longitude()).to_radians();

    let h = ((p2 - p1) / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    let distance_km = 2.0 * EARTH_RADIUS_KM * h.sqrt().min(1.0).asin();
    if distance_km < 0.001 {
        return None;
    }

    let y = dl.sin() * p2.cos();
    let x = p1.cos() * p2.sin() - p1.sin() * p2.cos() * dl.cos();
    let bearing_deg = if x.hypot(y) < 1e-12 {
        0.0
    } else {
        let b = y.atan2(x).to_degrees().rem_euclid(360.0);
        if b >= 360.0 { 0.0 } else { b }
    };
    Some(Qibla {
        bearing_deg,
        distance_km,
    })
}
