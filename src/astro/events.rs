//! Solar transit, hour-angle events and Asr (Meeus, chapter 15).
//!
//! The Sun's position is computed at 0h UT of the previous, current and next
//! day and interpolated with Meeus eq. 3.3. ΔT is taken as zero (see
//! [`super::sun`]). Times are UT hours relative to 0h UT of the date; they may
//! fall outside [0, 24) when the local solar day straddles a UTC midnight.

use jiff::civil::Date;

use super::julian::julian_day;
use super::sun::sun_position;

/// Rate of sidereal time, degrees per mean solar day (Meeus eq. 15.2).
const SIDEREAL_RATE: f64 = 360.985_647;

/// Iteration cap for [`SolarDay::time_at_altitude`].
const MAX_ITERATIONS: usize = 20;

/// Convergence threshold for [`SolarDay::time_at_altitude`], in days.
const CONVERGED_DAYS: f64 = 1e-7;

/// Altitude of the Sun's centre at sunrise and sunset, in degrees: standard
/// refraction and semi-diameter (0.833°), lowered by the horizon dip
/// 0.0347·√h when `use_elevation` is set and the elevation `h` (metres) is
/// positive.
pub(crate) fn standard_horizon_deg(elevation_m: f64, use_elevation: bool) -> f64 {
    let dip = if use_elevation && elevation_m > 0.0 {
        0.0347 * elevation_m.sqrt()
    } else {
        0.0
    };
    -0.833 - dip
}

/// Solar data for one civil date at one place.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SolarDay {
    latitude_deg: f64,
    /// Positive east.
    longitude_deg: f64,
    /// Apparent sidereal time at Greenwich at 0h UT of the date.
    sidereal_deg: f64,
    /// Right ascension at 0h UT of the previous, current and next day,
    /// unwrapped so the three values are continuous.
    right_ascension_deg: [f64; 3],
    /// Declination at 0h UT of the previous, current and next day.
    declination_deg: [f64; 3],
    /// Transit as a fraction of a day from 0h UT of the date.
    transit_day: f64,
}

impl SolarDay {
    /// Solar data for `date` at the given latitude and longitude (degrees,
    /// longitude positive east).
    pub(crate) fn new(date: Date, latitude_deg: f64, longitude_deg: f64) -> Self {
        let jd = julian_day(date, 0.0);
        let [prev, cur, next] = [jd - 1.0, jd, jd + 1.0].map(sun_position);
        let ra = cur.right_ascension_deg;
        let mut day = Self {
            latitude_deg,
            longitude_deg,
            sidereal_deg: cur.apparent_sidereal_deg,
            right_ascension_deg: [
                ra + wrap_180(prev.right_ascension_deg - ra),
                ra,
                ra + wrap_180(next.right_ascension_deg - ra),
            ],
            declination_deg: [
                prev.declination_deg,
                cur.declination_deg,
                next.declination_deg,
            ],
            transit_day: 0.0,
        };
        // Eq. 15.1 with longitude positive east, taken as the transit nearest
        // to local mean noon so the local solar day stays together.
        let estimate = (ra - longitude_deg - day.sidereal_deg) / 360.0;
        let mean_noon = 0.5 - longitude_deg / 360.0;
        let mut m = estimate - (estimate - mean_noon).round();
        for _ in 0..3 {
            m -= wrap_180(day.hour_angle(m)) / 360.0;
        }
        day.transit_day = m;
        day
    }

    /// Solar transit (local apparent noon) in UT hours.
    pub(crate) fn transit_utc_hours(&self) -> f64 {
        self.transit_day * 24.0
    }

    /// UT hours at which the Sun's centre reaches `altitude_deg`, before or
    /// after transit. Returns `None` when the Sun does not reach that
    /// altitude on this day (|cos H| > 1), or when the refinement does not
    /// converge to |Δm| < 1e-7 day within [`MAX_ITERATIONS`].
    pub(crate) fn time_at_altitude(&self, altitude_deg: f64, after_transit: bool) -> Option<f64> {
        let mut m = self.transit_day;
        for _ in 0..MAX_ITERATIONS {
            let step = self.altitude_step(altitude_deg, after_transit, m)?;
            m += step;
            if step.abs() < CONVERGED_DAYS {
                return Some(m * 24.0);
            }
        }
        None
    }

    /// One fixed-point refinement of Meeus' m1/m2 at `m`: the hour angle at
    /// `m` must equal the hour angle H0 for the declination interpolated at
    /// `m`. Returns the correction to `m` in days, or `None` when |cos H| > 1.
    fn altitude_step(&self, altitude_deg: f64, after_transit: bool, m: f64) -> Option<f64> {
        let (sin_lat, cos_lat) = self.latitude_deg.to_radians().sin_cos();
        let sin_alt = altitude_deg.to_radians().sin();
        let sign = if after_transit { 1.0 } else { -1.0 };
        let (sin_dec, cos_dec) = self.declination(m).to_radians().sin_cos();
        let cos_h = (sin_alt - sin_lat * sin_dec) / (cos_lat * cos_dec);
        if cos_h.is_nan() || cos_h.abs() > 1.0 {
            return None;
        }
        let target = sign * cos_h.acos().to_degrees();
        // Hour angle kept continuous with the elapsed time since transit.
        let expected = (m - self.transit_day) * SIDEREAL_RATE;
        let current = expected + wrap_180(self.hour_angle(m) - expected);
        Some((target - current) / SIDEREAL_RATE)
    }

    /// Asr in UT hours: the afternoon time when an object's shadow equals
    /// `shadow_factor` times its length plus its shadow length at noon.
    /// Returns `None` when the Sun does not reach that altitude.
    pub(crate) fn asr_utc_hours(&self, shadow_factor: f64) -> Option<f64> {
        let noon_zenith = 90.0 - self.noon_altitude_deg();
        if noon_zenith.is_nan()
            || noon_zenith >= 90.0
            || shadow_factor.is_nan()
            || shadow_factor <= 0.0
        {
            return None;
        }
        let altitude = (1.0 / (shadow_factor + noon_zenith.to_radians().tan()))
            .atan()
            .to_degrees();
        self.time_at_altitude(altitude, true)
    }

    /// Altitude of the Sun's centre at transit, in degrees (no refraction).
    pub(crate) fn noon_altitude_deg(&self) -> f64 {
        90.0 - (self.latitude_deg - self.declination(self.transit_day)).abs()
    }

    /// Local hour angle of the Sun (degrees, unnormalised) at `m` days
    /// after 0h UT of the date.
    fn hour_angle(&self, m: f64) -> f64 {
        self.sidereal_deg + SIDEREAL_RATE * m + self.longitude_deg - self.right_ascension(m)
    }

    fn right_ascension(&self, m: f64) -> f64 {
        interpolate(self.right_ascension_deg, m)
    }

    fn declination(&self, m: f64) -> f64 {
        interpolate(self.declination_deg, m)
    }
}

/// Meeus eq. 3.3: three tabular values one day apart, centre at n = 0.
fn interpolate([y1, y2, y3]: [f64; 3], n: f64) -> f64 {
    let a = y2 - y1;
    let b = y3 - y2;
    y2 + n / 2.0 * (a + b + n * (b - a))
}

/// Reduces an angle to [-180, 180).
fn wrap_180(degrees: f64) -> f64 {
    (degrees + 180.0).rem_euclid(360.0) - 180.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    /// Exactly `n` refinements with no convergence check.
    fn fixed_iterations(day: &SolarDay, altitude: f64, after: bool, n: usize) -> Option<f64> {
        let mut m = day.transit_day;
        for _ in 0..n {
            m += day.altitude_step(altitude, after, m)?;
        }
        Some(m * 24.0)
    }

    #[test]
    fn near_polar_converges_or_none() {
        let (mut agreed, mut none) = (0, 0);
        for lat in [75.0, 78.2, 80.0, 82.5, 85.0, -78.0] {
            for d in [
                date(2026, 2, 20),
                date(2026, 3, 20),
                date(2026, 4, 15),
                date(2026, 8, 25),
                date(2026, 9, 23),
                date(2026, 10, 20),
            ] {
                let day = SolarDay::new(d, lat, 15.6);
                for altitude in [-0.833, -6.0, -12.0, -18.0, 5.0] {
                    for after in [false, true] {
                        match day.time_at_altitude(altitude, after) {
                            Some(h) => {
                                let reference = fixed_iterations(&day, altitude, after, 50);
                                let r = reference.unwrap_or(f64::NAN);
                                assert!(
                                    (h - r).abs() < 1e-5,
                                    "{lat} {d} {altitude} {after}: {h} vs {r}"
                                );
                                agreed += 1;
                            }
                            None => none += 1,
                        }
                    }
                }
            }
        }
        // Both branches are exercised.
        assert!(agreed > 50 && none > 10, "{agreed} {none}");
    }
}
