//! Julian day and Julian century (Meeus, chapter 7).

use jiff::civil::Date;

/// Julian day for a Gregorian calendar date at `ut_hours` hours UT.
///
/// Pure formula check: range limits are enforced by the public entry points.
#[allow(dead_code)] // consumed by later tasks
pub(crate) fn julian_day(date: Date, ut_hours: f64) -> f64 {
    let (mut y, mut m) = (i32::from(date.year()), i32::from(date.month()));
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let a = (f64::from(y) / 100.0).floor();
    let b = 2.0 - a + (a / 4.0).floor();
    let day = f64::from(date.day()) + ut_hours / 24.0;
    (365.25 * f64::from(y + 4716)).floor() + (30.6001 * f64::from(m + 1)).floor() + day + b - 1524.5
}

/// Julian centuries since J2000.0 (JD 2451545.0).
#[allow(dead_code)] // consumed by later tasks
pub(crate) fn julian_century(jd: f64) -> f64 {
    (jd - 2_451_545.0) / 36_525.0
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use jiff::civil::date;

    #[test]
    fn julian_day_meeus() {
        let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{a} vs {b}");
        // Meeus prints 2436116.31 (rounded); the exact value is 2436116.30833...
        assert!((julian_day(date(1957, 10, 4), 19.4) - 2436116.31).abs() < 0.005);
        close(julian_day(date(1957, 10, 4), 19.4), 2436115.5 + 19.4 / 24.0);
        close(julian_day(date(2000, 1, 1), 12.0), 2451545.0);
        close(julian_day(date(1600, 12, 31), 0.0), 2305812.5);
    }

    #[test]
    fn julian_century_epoch() {
        assert_eq!(julian_century(2451545.0), 0.0);
        assert!((julian_century(2451545.0 + 36525.0) - 1.0).abs() < 1e-12);
    }
}
