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
//! - Above 55°: the one-seventh of the night (Sab'u Lail) replaces the
//!   angle: Fajr is the later of the function and the start of the night's
//!   last seventh, Isha the earlier of the function and the end of its first
//!   seventh.
//!
//! The text also says that above 60°, with a day over 18 h or under 6 h,
//! the committee slides to 60°. Its published timetables do not: for
//! Reykjavik (64.1°) and Fairbanks (64.8°), 2026, every day matches the
//! rule above at the true latitude, in summer (day up to 21 h) and in
//! winter (day down to 3.7 h), within 1 minute. So does every other day
//! checked: London, Karachi, Edinburgh, Oslo, Helsinki and Trondheim, 2,920
//! days for each of Fajr, general Isha and ahmer Isha. rs-salah follows the
//! timetable.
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

use crate::high_latitude::{Night, seventh};
use crate::params::Shafaq;
use crate::times::{Event, Reason, TimeStatus, Timed};

/// Latitude (degrees) up to which the 18° angle bounds the functions; above
/// it, the seventh of the night does.
const ANGLE_LIMIT_DEG: f64 = 55.0;

/// Which twilight is being combined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Twilight {
    /// Takes the later of its candidates.
    Fajr,
    /// Takes the earlier of its candidates.
    Isha,
}

/// The committee's time for `twilight` at `latitude_deg`:
/// - `function`: the seasonal function's time (UT seconds);
/// - `angle`: the 18° time;
/// - `night`: Fajr's night ending at its sunrise, or Isha's night starting
///   at its sunset.
pub(crate) fn combine(
    twilight: Twilight,
    latitude_deg: f64,
    function: f64,
    angle: Event,
    night: Result<Night, Reason>,
) -> Timed {
    let pick = |a: f64, b: f64| match twilight {
        Twilight::Fajr => a.max(b),
        Twilight::Isha => a.min(b),
    };
    let computed = |t: f64| (Ok(t), TimeStatus::Computed);
    if latitude_deg.abs() <= ANGLE_LIMIT_DEG {
        return computed(angle.map_or(function, |a| pick(function, a)));
    }
    let Ok(night) = night else {
        return computed(function);
    };
    let bound = match twilight {
        Twilight::Fajr => night.last(1.0 / 7.0),
        Twilight::Isha => night.first(1.0 / 7.0),
    };
    if pick(function, bound) == function {
        computed(function)
    } else {
        seventh(bound)
    }
}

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

    use crate::params::HighLatitudeRule;

    const SEVENTH: TimeStatus = TimeStatus::Adjusted(HighLatitudeRule::SeventhOfNight);

    fn night(sunset: f64, sunrise: f64) -> Result<Night, Reason> {
        Night::new(Ok(sunset), Ok(sunrise))
    }

    #[test]
    fn combine_up_to_55_uses_the_angle() {
        let n = night(0.0, 7.0 * 3600.0);
        // Fajr: the later; Isha: the earlier; a missing angle leaves the function.
        assert_eq!(
            combine(Twilight::Fajr, 55.0, 100.0, Ok(200.0), n),
            (Ok(200.0), TimeStatus::Computed)
        );
        assert_eq!(
            combine(Twilight::Fajr, 51.5, 300.0, Ok(200.0), n),
            (Ok(300.0), TimeStatus::Computed)
        );
        assert_eq!(
            combine(Twilight::Isha, -40.0, 300.0, Ok(200.0), n),
            (Ok(200.0), TimeStatus::Computed)
        );
        let missing = Err(Reason::SunNeverReachesAngle);
        assert_eq!(
            combine(Twilight::Isha, 50.0, 300.0, missing, n),
            (Ok(300.0), TimeStatus::Computed)
        );
    }

    #[test]
    fn combine_above_55_uses_the_seventh() {
        // A 14 h night from 0 to 50 400 s: the seventh is 7 200 s.
        let n = night(0.0, 50_400.0);
        let angle = Ok(1.0); // ignored above 55°
        // Summer-like: the function is earlier than the last seventh.
        assert_eq!(
            combine(Twilight::Fajr, 64.0, 40_000.0, angle, n),
            (Ok(43_200.0), SEVENTH)
        );
        // Winter-like (day under 6 h): the function is later and is kept.
        assert_eq!(
            combine(Twilight::Fajr, 64.0, 45_000.0, angle, n),
            (Ok(45_000.0), TimeStatus::Computed)
        );
        assert_eq!(
            combine(Twilight::Isha, 57.0, 9_000.0, angle, n),
            (Ok(7_200.0), SEVENTH)
        );
        assert_eq!(
            combine(Twilight::Isha, -70.0, 5_000.0, angle, n),
            (Ok(5_000.0), TimeStatus::Computed)
        );
        // No night: the function.
        let none = Err(Reason::SunNeverRises);
        assert_eq!(
            combine(Twilight::Isha, 66.0, 5_000.0, angle, none),
            (Ok(5_000.0), TimeStatus::Computed)
        );
    }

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
