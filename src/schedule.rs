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
    /// The latest of Fajr, Sunrise, Dhuhr, Asr, Maghrib and Isha whose time is
    /// at or before `at`; `None` before Fajr. Unavailable times are skipped.
    #[must_use]
    pub fn current(&self, at: Timestamp) -> Option<Prayer> {
        SCHEDULED
            .iter()
            .filter_map(|&p| self.get(p).map(|z| (p, z.timestamp())))
            .filter(|&(_, t)| t <= at)
            .max_by_key(|&(_, t)| t)
            .map(|(p, _)| p)
    }

    /// The earliest of the six prayers strictly after `at`; `None` after Isha.
    /// Unavailable times are skipped.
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
