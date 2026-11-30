//! Moonsighting Committee Worldwide: Fajr and Isha as functions of latitude
//! and season.
//!
//! Source: Syed Khalid Shaukat (founder of moonsighting.com and the
//! committee), section 11.0 "Functions of latitude and seasons for Fajr and
//! Isha", and moonsighting.com/how-we.html (both checked 2026-11-30). Written
//! fresh from that description:
//!
//! - Each function is 75 minutes plus a latitude term, at four seasonal
//!   knots `a, b, c, d = 75 + k/55 · |latitude|` minutes, linear between
//!   them over the day of the year counted from the winter solstice
//!   (December 21 north, June 21 south): a → b over 91 days, b → c, c → d,
//!   d → c and c → b over 46 days each, then b → a over the remaining days.
//! - Fajr is that many minutes before sunrise; Isha that many after sunset.
//! - Up to 55°: Fajr is the later of the function and the 18° angle; Isha
//!   the earlier.
//! - From 55° to 60°: the one-seventh of the night replaces the angle.
//! - Above 60°, when the day is longer than 18 h or shorter than 6 h:
//!   one-seventh of the night at 60°.
//!
//! The published section gives the knots for Fajr and for the general
//! Shafaq. The red (ahmer) and white (abyad) Shafaq are not in it; their
//! knots were fitted by least squares to the committee's own 2026
//! timetables (moonsighting.com/pray.php, London and Karachi, fetched
//! 2026-11-30), with the engine's sunset and the 18° bound:
//!
//! - abyad: base 75 minutes (the section's white-Shafaq time at the
//!   equator); fitted on London, since Karachi's abyad Isha is the 18°
//!   time all year. Residual over all 730 days: max 0.63, median 0.25 min.
//! - ahmer: the base fits to 62 minutes (61.97 free). Residual over all
//!   730 days: max 0.60, median 0.23 min.
//!
//! The same procedure reproduces the published Fajr and general knots
//! (general refit: 74.98 + [25.64, 2.04, −9.13, 6.01]).

use jiff::civil::{Date, date};

use crate::params::Shafaq;

/// Latitude (degrees) up to which the 18° angle bounds the functions.
pub(crate) const ANGLE_LIMIT_DEG: f64 = 55.0;
/// Latitude (degrees) above which a too long or too short day slides to 60°.
pub(crate) const SLIDE_LIMIT_DEG: f64 = 60.0;
/// Longest and shortest day (hours) kept at the true latitude above 60°.
pub(crate) const DAY_RANGE_HOURS: (f64, f64) = (6.0, 18.0);

/// Minutes at the equator, and the coefficients k for the knots a, b, c, d
/// (minutes per 55° of latitude).
struct Knots {
    base: f64,
    k: [f64; 4],
}

/// Published (section 11.1).
const FAJR: Knots = Knots {
    base: 75.0,
    k: [28.65, 19.44, 32.74, 48.1],
};
/// Published (section 11.2).
const ISHA_GENERAL: Knots = Knots {
    base: 75.0,
    k: [25.6, 2.05, -9.21, 6.14],
};
/// Fitted to the committee's timetable.
const ISHA_AHMER: Knots = Knots {
    base: 62.0,
    k: [17.48, -7.18, 5.09, 19.44],
};
/// Fitted to the committee's timetable.
const ISHA_ABYAD: Knots = Knots {
    base: 75.0,
    k: [25.61, 7.13, 36.86, 81.8],
};

/// Minutes of Fajr before sunrise.
pub(crate) fn fajr_minutes(latitude_deg: f64, day: Date) -> f64 {
    seasonal_minutes(FAJR, latitude_deg, day)
}

/// Minutes of Isha after sunset.
pub(crate) fn isha_minutes(latitude_deg: f64, day: Date, shafaq: Shafaq) -> f64 {
    let knots = match shafaq {
        Shafaq::General => ISHA_GENERAL,
        Shafaq::Ahmer => ISHA_AHMER,
        Shafaq::Abyad => ISHA_ABYAD,
    };
    seasonal_minutes(knots, latitude_deg, day)
}

fn seasonal_minutes(knots: Knots, latitude_deg: f64, day: Date) -> f64 {
    let lat = latitude_deg.abs();
    let [a, b, c, d] = knots.k.map(|k| knots.base + k / 55.0 * lat);
    let n = days_since_winter_solstice(latitude_deg, day);
    let ramp = |from: f64, to: f64, span: f64, start: f64| from + (to - from) / span * (n - start);
    if n < 91.0 {
        ramp(a, b, 91.0, 0.0)
    } else if n < 137.0 {
        ramp(b, c, 46.0, 91.0)
    } else if n < 183.0 {
        ramp(c, d, 46.0, 137.0)
    } else if n < 229.0 {
        ramp(d, c, 46.0, 183.0)
    } else if n < 275.0 {
        ramp(c, b, 46.0, 229.0)
    } else {
        ramp(b, a, 91.0, 275.0)
    }
}

/// Days since the most recent winter solstice date: December 21 in the
/// northern hemisphere (and on the equator), June 21 in the southern.
fn days_since_winter_solstice(latitude_deg: f64, day: Date) -> f64 {
    let (month, dd) = if latitude_deg >= 0.0 {
        (12, 21)
    } else {
        (6, 21)
    };
    let this_year = date(day.year(), month, dd);
    let start = if day >= this_year {
        this_year
    } else {
        date(day.year() - 1, month, dd)
    };
    let span = day.since(start).map(|s| s.get_days()).unwrap_or(0);
    f64::from(span)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_count_from_solstice() {
        assert_eq!(days_since_winter_solstice(40.0, date(2026, 12, 21)), 0.0);
        assert_eq!(days_since_winter_solstice(40.0, date(2027, 1, 1)), 11.0);
        assert_eq!(days_since_winter_solstice(40.0, date(2026, 12, 20)), 364.0);
        assert_eq!(days_since_winter_solstice(-40.0, date(2026, 6, 21)), 0.0);
        assert_eq!(days_since_winter_solstice(-40.0, date(2026, 6, 20)), 364.0);
    }

    #[test]
    fn equator_is_75_minutes() {
        for d in [date(2026, 1, 1), date(2026, 6, 21), date(2026, 9, 30)] {
            assert!((fajr_minutes(0.0, d) - 75.0).abs() < 1e-12);
            assert!((isha_minutes(0.0, d, Shafaq::General) - 75.0).abs() < 1e-12);
            assert!((isha_minutes(0.0, d, Shafaq::Abyad) - 75.0).abs() < 1e-12);
            assert!((isha_minutes(0.0, d, Shafaq::Ahmer) - 62.0).abs() < 1e-12);
        }
    }

    #[test]
    fn knots_at_55_degrees() {
        // At 55° each knot is 75 + k minutes.
        let at = |m, d| fajr_minutes(55.0, date(2026, m, d));
        assert!((at(12, 21) - (75.0 + 28.65)).abs() < 1e-9); // day 0: a
        assert!((at(3, 22) - (75.0 + 19.44)).abs() < 1e-9); // day 91: b
        assert!((at(6, 22) - (75.0 + 48.1)).abs() < 1e-9); // day 183: d
    }
}
