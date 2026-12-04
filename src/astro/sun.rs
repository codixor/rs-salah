//! Apparent solar position (Meeus, chapters 12, 22 and 25).
//!
//! Uses the low-accuracy solar series of chapter 25 (about 0.01°), the
//! low-accuracy nutation terms of chapter 22 and the apparent sidereal time
//! of chapter 12. The argument is treated as both UT and TT: ΔT is ignored,
//! which shifts solar events by well under 2 s for 1900–2200.

use super::julian::julian_century;

/// Apparent equatorial position of the Sun and the apparent sidereal time
/// at Greenwich, all in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SunPosition {
    /// Apparent declination, in [-90, 90].
    pub(crate) declination_deg: f64,
    /// Apparent right ascension, in [0, 360).
    pub(crate) right_ascension_deg: f64,
    /// Apparent sidereal time at Greenwich, in [0, 360).
    pub(crate) apparent_sidereal_deg: f64,
}

/// Arcseconds to degrees.
const ARCSEC: f64 = 1.0 / 3600.0;

/// Apparent solar position for the Julian day `jd`.
pub(crate) fn sun_position(jd: f64) -> SunPosition {
    let t = julian_century(jd);
    let t2 = t * t;

    // Chapter 25: geometric mean longitude, mean anomaly, equation of centre.
    let l0 = 280.46646 + 36000.76983 * t + 0.000_303_2 * t2;
    let m = (357.52911 + 35999.05029 * t - 0.000_153_7 * t2).to_radians();
    let c = (1.914_602 - 0.004_817 * t - 0.000_014 * t2) * m.sin()
        + (0.019_993 - 0.000_101 * t) * (2.0 * m).sin()
        + 0.000_289 * (3.0 * m).sin();
    let true_longitude = l0 + c;

    let (nutation_longitude, obliquity) = orientation(t);

    // Apparent longitude: aberration (-20.4898"/R, R ≈ 1 AU) plus nutation.
    let lambda = (true_longitude - 0.005_69 + nutation_longitude).to_radians();

    // Eq. 25.6 and 25.7 with the true obliquity.
    let right_ascension = (obliquity.cos() * lambda.sin()).atan2(lambda.cos());
    let declination = (obliquity.sin() * lambda.sin()).asin();

    // Chapter 12: mean sidereal time (eq. 12.4) plus the equation of the equinoxes.
    let mean_sidereal =
        280.460_618_37 + 360.985_647_366_29 * (jd - 2_451_545.0) + 0.000_387_933 * t2
            - t2 * t / 38_710_000.0;
    let apparent_sidereal = mean_sidereal + nutation_longitude * obliquity.cos();

    SunPosition {
        declination_deg: declination.to_degrees(),
        right_ascension_deg: right_ascension.to_degrees().rem_euclid(360.0),
        apparent_sidereal_deg: apparent_sidereal.rem_euclid(360.0),
    }
}

// Nutation in longitude (degrees) and true obliquity (radians).
pub(crate) fn orientation(t: f64) -> (f64, f64) {
    let t2 = t * t;
    // Chapter 22, low-accuracy nutation in longitude and obliquity.
    let omega = (125.04452 - 1_934.136_261 * t).to_radians();
    let l_sun = (280.4665 + 36000.7698 * t).to_radians();
    let l_moon = (218.3165 + 481267.8813 * t).to_radians();
    let nutation_longitude =
        (-17.20 * omega.sin() - 1.32 * (2.0 * l_sun).sin() - 0.23 * (2.0 * l_moon).sin()
            + 0.21 * (2.0 * omega).sin())
            * ARCSEC;
    let nutation_obliquity =
        (9.20 * omega.cos() + 0.57 * (2.0 * l_sun).cos() + 0.10 * (2.0 * l_moon).cos()
            - 0.09 * (2.0 * omega).cos())
            * ARCSEC;

    // Mean obliquity, eq. 22.2, then the true obliquity.
    let mean_obliquity =
        23.0 + 26.0 / 60.0 + (21.448 - 46.8150 * t - 0.000_59 * t2 + 0.001_813 * t2 * t) * ARCSEC;
    let obliquity = (mean_obliquity + nutation_obliquity).to_radians();

    (nutation_longitude, obliquity)
}
