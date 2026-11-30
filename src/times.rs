//! Prayer times for one date at one place.

use jiff::civil::{Date, date};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

use crate::astro::events::{SolarDay, standard_horizon_deg};
use crate::method::{IshaRule, MaghribRule, MethodParams};
use crate::params::{Adjustments, HighLatitudeRule, Params, PolarRule, Rounding};
use crate::{Coordinates, Error};

/// The times a [`PrayerTimes`] holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Prayer {
    /// Dawn: the start of Fajr.
    Fajr,
    /// Sunrise: the end of Fajr.
    Sunrise,
    /// Solar noon: the start of Dhuhr.
    Dhuhr,
    /// The start of Asr.
    Asr,
    /// Sunset.
    Sunset,
    /// The start of Maghrib.
    Maghrib,
    /// The start of Isha.
    Isha,
    /// The middle of the night (sunset to the next Fajr).
    Midnight,
    /// The start of the last third of the night.
    LastThird,
}

const PRAYERS: usize = 9;

/// How a time was obtained, or why it is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TimeStatus {
    /// Computed directly from the method.
    Computed,
    /// Replaced by a high-latitude rule.
    Adjusted(HighLatitudeRule),
    /// Taken from a polar rule.
    Polar(PolarRule),
    /// Not available, with the reason.
    Unavailable(Reason),
}

/// Why a time is unavailable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Reason {
    /// The Sun does not reach the required altitude on this day.
    SunNeverReachesAngle,
    /// The Sun stays below the horizon all day.
    SunNeverRises,
    /// The Sun stays above the horizon all day.
    SunNeverSets,
}

/// Prayer times for one civil date.
#[derive(Debug, Clone, PartialEq)]
pub struct PrayerTimes {
    date: Date,
    times: [Option<ZonedDateTime>; PRAYERS],
    status: [TimeStatus; PRAYERS],
}

/// The supported dates.
const FIRST_DATE: Date = date(1900, 1, 1);
const LAST_DATE: Date = date(2200, 12, 31);

/// An event as UT seconds since the Unix epoch, or why it is missing.
type Event = Result<f64, Reason>;

impl PrayerTimes {
    /// Computes the times for `date` at `coords`, expressed in `tz`.
    ///
    /// The solar day used is the one whose transit is closest to local noon
    /// of `date`. Isha, Midnight and the last third may fall on the next
    /// civil day.
    pub fn compute(
        date: Date,
        coords: &Coordinates,
        tz: &TimeZone,
        params: &Params,
    ) -> Result<PrayerTimes, Error> {
        if !(FIRST_DATE..=LAST_DATE).contains(&date) {
            return Err(Error::UnsupportedDate);
        }
        validate(&params.method)?;
        let day = SolarDays::locate(date, coords, tz)?;
        let events = day.events(params, coords.elevation_m());
        let adjust = total_adjustments(&params.method.adjustments, &params.extra);
        let mut times: [Option<ZonedDateTime>; PRAYERS] = Default::default();
        let mut status = [TimeStatus::Computed; PRAYERS];
        for (i, event) in events.into_iter().enumerate() {
            let zoned = event.and_then(|t| {
                to_zoned(t, adjust[i], params.rounding, tz).ok_or(Reason::SunNeverReachesAngle)
            });
            match zoned {
                Ok(z) => times[i] = Some(z),
                Err(reason) => status[i] = TimeStatus::Unavailable(reason),
            }
        }
        Ok(PrayerTimes {
            date,
            times,
            status,
        })
    }

    /// The time of `prayer`, if available.
    pub fn get(&self, prayer: Prayer) -> Option<&ZonedDateTime> {
        self.times[prayer as usize].as_ref()
    }

    /// How the time of `prayer` was obtained, or why it is missing.
    pub fn status(&self, prayer: Prayer) -> TimeStatus {
        self.status[prayer as usize]
    }

    /// The civil date these times are for.
    pub fn date(&self) -> Date {
        self.date
    }
}

fn validate(m: &MethodParams) -> Result<(), Error> {
    let below_horizon = |a: f64| a > 0.0 && a < 90.0;
    if !below_horizon(m.fajr_angle) {
        return Err(Error::InvalidParams(
            "Fajr angle must be in (0, 90) degrees",
        ));
    }
    if let IshaRule::Angle(a) = m.isha {
        if !below_horizon(a) {
            return Err(Error::InvalidParams(
                "Isha angle must be in (0, 90) degrees",
            ));
        }
    }
    if let MaghribRule::Angle(a) = m.maghrib {
        if !below_horizon(a) {
            return Err(Error::InvalidParams(
                "Maghrib angle must be in (0, 90) degrees",
            ));
        }
    }
    Ok(())
}

/// Method plus caller adjustments in minutes, indexed like [`Prayer`].
fn total_adjustments(method: &Adjustments, extra: &Adjustments) -> [i32; PRAYERS] {
    let sum = |a: i16, b: i16| i32::from(a) + i32::from(b);
    [
        sum(method.fajr, extra.fajr),
        sum(method.sunrise, extra.sunrise),
        sum(method.dhuhr, extra.dhuhr),
        sum(method.asr, extra.asr),
        0,
        sum(method.maghrib, extra.maghrib),
        sum(method.isha, extra.isha),
        0,
        0,
    ]
}

/// The solar day for a civil date, and the one after it (for the next Fajr).
struct SolarDays {
    today: SolarDay,
    tomorrow: SolarDay,
    /// 0h UT of `today`'s date, in seconds since the Unix epoch.
    epoch: f64,
}

impl SolarDays {
    /// Picks the solar day whose transit is closest to local noon of `date`.
    fn locate(date: Date, coords: &Coordinates, tz: &TimeZone) -> Result<SolarDays, Error> {
        let (lat, lon) = (coords.latitude(), coords.longitude());
        let noon = tz
            .to_timestamp(date.at(12, 0, 0, 0))
            .map_err(|e| Error::TimeZone(e.to_string()))?;
        let mut base = date;
        let mut today = SolarDay::new(base, lat, lon);
        let lead_hours =
            (noon.as_second() - utc_start(base)?) as f64 / 3600.0 - today.transit_utc_hours();
        if lead_hours > 12.0 {
            base = base.tomorrow().map_err(|_| Error::UnsupportedDate)?;
            today = SolarDay::new(base, lat, lon);
        } else if lead_hours < -12.0 {
            base = base.yesterday().map_err(|_| Error::UnsupportedDate)?;
            today = SolarDay::new(base, lat, lon);
        }
        let next = base.tomorrow().map_err(|_| Error::UnsupportedDate)?;
        Ok(SolarDays {
            today,
            tomorrow: SolarDay::new(next, lat, lon),
            epoch: utc_start(base)? as f64,
        })
    }

    /// Every event, indexed like [`Prayer`], before adjustment and rounding.
    fn events(&self, params: &Params, elevation_m: f64) -> [Event; PRAYERS] {
        let m = &params.method;
        let at = |day: &SolarDay, epoch: f64, altitude: f64, after_transit: bool| {
            day.time_at_altitude(altitude, after_transit)
                .map(|h| epoch + h * 3600.0)
                .ok_or(Reason::SunNeverReachesAngle)
        };
        let today = |altitude, after_transit| at(&self.today, self.epoch, altitude, after_transit);

        let horizon = standard_horizon_deg(elevation_m, params.elevation.unwrap_or(m.elevation));
        let no_horizon = if self.today.noon_altitude_deg() < horizon {
            Reason::SunNeverRises
        } else {
            Reason::SunNeverSets
        };
        let sunrise = today(horizon, false).map_err(|_| no_horizon);
        let sunset = today(horizon, true).map_err(|_| no_horizon);
        let fajr = today(-m.fajr_angle, false);
        let dhuhr = Ok(self.epoch + self.today.transit_utc_hours() * 3600.0);
        let asr = match self.today.asr_utc_hours(params.madhab.shadow_factor()) {
            Some(h) => Ok(self.epoch + h * 3600.0),
            None if no_horizon == Reason::SunNeverRises => Err(no_horizon),
            None => Err(Reason::SunNeverReachesAngle),
        };
        let maghrib = match m.maghrib {
            MaghribRule::Angle(a) => today(-a, true),
            MaghribRule::Interval(minutes) => sunset.map(|t| t + f64::from(minutes) * 60.0),
            MaghribRule::Sunset => sunset,
        };
        let isha = match m.isha {
            IshaRule::Angle(a) => today(-a, true),
            IshaRule::Interval {
                minutes,
                ramadan_minutes,
            } => {
                let minutes = match ramadan_minutes {
                    Some(r) if params.ramadan => r,
                    _ => minutes,
                };
                maghrib.map(|t| t + f64::from(minutes) * 60.0)
            }
        };
        // The night runs from sunset to the next Fajr. `MidnightMode::Jafari`
        // measures it the same way until its sourced rule is added.
        let next_fajr = at(&self.tomorrow, self.epoch + 86_400.0, -m.fajr_angle, false);
        let night = sunset.and_then(|s| next_fajr.map(|f| (s, f - s)));
        let midnight = night.map(|(s, len)| s + len / 2.0);
        let last_third = night.map(|(s, len)| s + len * 2.0 / 3.0);
        [
            fajr, sunrise, dhuhr, asr, sunset, maghrib, isha, midnight, last_third,
        ]
    }
}

/// 0h UT of `date` in seconds since the Unix epoch.
fn utc_start(date: Date) -> Result<i64, Error> {
    TimeZone::UTC
        .to_timestamp(date.at(0, 0, 0, 0))
        .map(Timestamp::as_second)
        .map_err(|e| Error::TimeZone(e.to_string()))
}

/// Converts UT seconds to a zoned time: to the nearest second, plus
/// `adjust_minutes`, then rounded in local wall-clock time. `None` for a
/// non-finite or unrepresentable time.
fn to_zoned(
    ut_seconds: f64,
    adjust_minutes: i32,
    rounding: Rounding,
    tz: &TimeZone,
) -> Option<ZonedDateTime> {
    if !ut_seconds.is_finite() {
        return None;
    }
    let second = ut_seconds.round() as i64 + i64::from(adjust_minutes) * 60;
    let offset = i64::from(tz.to_offset(Timestamp::from_second(second).ok()?).seconds());
    let into_minute = (second + offset).rem_euclid(60);
    let shift = match rounding {
        Rounding::Nearest if into_minute >= 30 => 60 - into_minute,
        Rounding::Nearest => -into_minute,
        Rounding::Up if into_minute > 0 => 60 - into_minute,
        Rounding::Up | Rounding::None => 0,
    };
    Some(
        Timestamp::from_second(second + shift)
            .ok()?
            .to_zoned_datetime(tz.clone()),
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn rounded(second: i64, rounding: Rounding, tz: &TimeZone) -> i64 {
        to_zoned(second as f64, 0, rounding, tz)
            .unwrap()
            .timestamp()
            .as_second()
    }

    #[test]
    fn rounding_boundaries_in_local_time() {
        let utc = TimeZone::UTC;
        let minute: i64 = 1_800_000_000; // a whole minute
        assert_eq!(rounded(minute + 29, Rounding::Nearest, &utc), minute);
        assert_eq!(rounded(minute + 30, Rounding::Nearest, &utc), minute + 60);
        assert_eq!(rounded(minute + 1, Rounding::Up, &utc), minute + 60);
        assert_eq!(rounded(minute, Rounding::Up, &utc), minute);
        assert_eq!(rounded(minute + 29, Rounding::None, &utc), minute + 29);
        // An offset with seconds (Paris LMT, +0:09:21 until 1911): rounding
        // is to the local minute, not the UTC minute.
        let paris = TimeZone::get("Europe/Paris").unwrap();
        let t = TimeZone::UTC
            .to_timestamp(date(1905, 6, 1).at(12, 0, 0, 0))
            .unwrap()
            .as_second();
        let z = to_zoned(t as f64, 0, Rounding::Nearest, &paris).unwrap();
        assert_eq!(z.second(), 0);
    }

    #[test]
    fn non_finite_is_unavailable() {
        assert!(to_zoned(f64::NAN, 0, Rounding::None, &TimeZone::UTC).is_none());
        assert!(to_zoned(f64::INFINITY, 0, Rounding::None, &TimeZone::UTC).is_none());
    }
}
