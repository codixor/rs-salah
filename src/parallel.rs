//! Ordered batch calculations. Each input keeps its own civil date, site and
//! time zone. Identical inputs are not coalesced and errors stay in their slot.
//! Batches under eight items use the scalar path without starting a pool.

use crate::{
    Coordinates, Error, Params, PrayerTimes,
    crescent::{Evening, forecast},
    hijri::CalendarError,
};
use jiff::{civil::Date, tz::TimeZone};
use rayon::prelude::*;

fn batch<T: Sync, U: Send>(items: &[T], f: impl Fn(&T) -> U + Sync + Send) -> Vec<U> {
    if items.len() < 8 {
        items.iter().map(f).collect()
    } else {
        items.par_iter().map(f).collect()
    }
}

/// Compute a calendar or a group of cities, in request order. Pass the
/// appropriate parameters (including the Ramadan flag) for each local date.
pub fn prayer_times(
    requests: &[(Date, &Coordinates, &TimeZone, &Params)],
) -> Vec<Result<PrayerTimes, Error>> {
    batch(requests, |&(d, c, tz, p)| PrayerTimes::compute(d, c, tz, p))
}

/// Evaluate Yallop and Odeh crescent visibility for independent evenings.
pub fn forecasts(
    requests: &[(Date, &Coordinates, &TimeZone)],
) -> Vec<Result<Evening, CalendarError>> {
    batch(requests, |&(d, c, tz)| forecast(d, c, tz))
}
