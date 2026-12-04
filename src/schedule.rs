//! Current/next prayer lookups and multi-day schedules.

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Span, Timestamp, ZonedDateTime};

use crate::coords::Coordinates;
use crate::error::Error;
use crate::params::Params;
use crate::times::{Prayer, PrayerTimes};

/// The prayers that count as "current" or "next" (not Sunset, Midnight or LastThird).
const SCHEDULED: [Prayer; 6] = [
    Prayer::Fajr,
    Prayer::Sunrise,
    Prayer::Dhuhr,
    Prayer::Asr,
    Prayer::Maghrib,
    Prayer::Isha,
];

impl PrayerTimes {
    /// The latest of Fajr, Sunrise, Dhuhr, Asr, Maghrib and Isha of this date
    /// whose time is at or before `at`. Unavailable times are skipped.
    ///
    /// Returns `None` before this date's Fajr: between midnight and Fajr the
    /// current prayer is the previous date's Isha, so ask the previous
    /// date's `PrayerTimes`.
    #[must_use]
    pub fn current(&self, at: Timestamp) -> Option<Prayer> {
        SCHEDULED
            .iter()
            .filter_map(|&p| self.get(p).map(|z| (p, z.timestamp())))
            .filter(|&(_, t)| t <= at)
            .max_by_key(|&(_, t)| t)
            .map(|(p, _)| p)
    }

    /// The earliest of this date's six prayers strictly after `at`.
    /// Unavailable times are skipped.
    ///
    /// Returns `None` after this date's Isha: the next prayer is then the
    /// following date's Fajr, so ask the following date's `PrayerTimes`.
    #[must_use]
    pub fn next(&self, at: Timestamp) -> Option<(Prayer, &ZonedDateTime)> {
        SCHEDULED
            .iter()
            .filter_map(|&p| self.get(p).map(|z| (p, z)))
            .filter(|(_, z)| z.timestamp() > at)
            .min_by_key(|(_, z)| z.timestamp())
    }
}

/// Prayer times for every date in `start..=end`.
///
/// Dates outside the supported range and dates skipped by the time zone each
/// yield an error. Iteration continues with the following civil date.
/// An empty iterator results when `start > end`.
///
/// Every date uses `params` as given, including `params.ramadan`. For a range
/// that crosses the start or end of Ramadan, use [`days_with_ramadan`].
pub fn days<'a>(
    start: Date,
    end: Date,
    coords: &'a Coordinates,
    tz: &'a TimeZone,
    params: &'a Params,
) -> impl Iterator<Item = Result<PrayerTimes, Error>> + 'a {
    let mut next = Some(start).filter(|d| *d <= end);
    std::iter::from_fn(move || {
        let d = next?;
        next = d
            .checked_add(Span::new().days(1))
            .ok()
            .filter(|n| *n <= end);
        Some(PrayerTimes::compute(d, coords, tz, params))
    })
}

/// Like [`days`], but `is_ramadan` decides `Params::ramadan` for each date,
/// so a method whose Isha interval changes in Ramadan (Umm al-Qura)
/// is right on both sides of its start and end. Follow your local authority.
/// For an evening-based interval see [crate::hijri::HijriCalendar::evening].
pub fn days_with_ramadan<'a, F>(
    start: Date,
    end: Date,
    coords: &'a Coordinates,
    tz: &'a TimeZone,
    params: &'a Params,
    mut is_ramadan: F,
) -> impl Iterator<Item = Result<PrayerTimes, Error>> + 'a
where
    F: FnMut(Date) -> bool + 'a,
{
    let mut next = Some(start).filter(|d| *d <= end);
    std::iter::from_fn(move || {
        let d = next?;
        next = d
            .checked_add(Span::new().days(1))
            .ok()
            .filter(|n| *n <= end);
        let mut day = *params;
        day.ramadan = is_ramadan(d);
        Some(PrayerTimes::compute(d, coords, tz, &day))
    })
}
