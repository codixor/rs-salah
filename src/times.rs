//! Prayer times for one date at one place.

use jiff::civil::{Date, date};
use jiff::tz::TimeZone;
use jiff::{Span, Timestamp, ZonedDateTime};

use crate::astro::events::{SolarDay, standard_horizon_deg};
use crate::high_latitude::{self, Night};
use crate::method::{IshaRule, MaghribRule, MethodParams, MidnightMode};
use crate::moonsighting::{self, Twilight};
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
    /// The middle of the night: from sunset to the next Fajr, or to the next
    /// sunrise, as [`MidnightMode`] sets.
    Midnight,
    /// The start of the last third of that night.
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
pub(crate) type Event = Result<f64, Reason>;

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
        for (i, (event, how)) in events.into_iter().enumerate() {
            let zoned = event.and_then(|t| {
                to_zoned(t, adjust[i], params.rounding, tz).ok_or(Reason::SunNeverReachesAngle)
            });
            match zoned {
                Ok(z) => {
                    times[i] = Some(z);
                    status[i] = how;
                }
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

/// The solar days around a civil date at one place: the day before (for
/// the sunset that starts Fajr's night) and the day after (for the next
/// sunrise and Fajr).
struct SolarDays {
    yesterday: SolarDay,
    today: SolarDay,
    tomorrow: SolarDay,
    /// The civil date of `today`.
    date: Date,
    /// 0h UT of `today`'s date, in seconds since the Unix epoch.
    epoch: f64,
    latitude: f64,
    longitude: f64,
}

/// Sunrise and sunset around the date, UT seconds.
#[derive(Clone, Copy)]
struct Horizon {
    prev_sunset: Event,
    sunrise: Event,
    sunset: Event,
    next_sunrise: Event,
}

/// The day whose Fajr is wanted.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Which {
    Today,
    Tomorrow,
}

/// A time and how it was obtained.
pub(crate) type Timed = (Event, TimeStatus);

impl Horizon {
    /// The night that ends at today's sunrise. On a day next to polar day or
    /// night, a missing previous sunset is taken as today's sunset less a
    /// day.
    fn past_night(&self) -> Result<Night, Reason> {
        let sunset = self
            .prev_sunset
            .or_else(|_| self.sunset.map(|t| t - 86_400.0));
        Night::new(sunset, self.sunrise)
    }

    /// The night from today's sunset to tomorrow's sunrise: Isha's and the
    /// next Fajr's. A missing next sunrise is taken as today's sunrise plus
    /// a day.
    fn coming_night(&self) -> Result<Night, Reason> {
        let sunrise = self
            .next_sunrise
            .or_else(|_| self.sunrise.map(|t| t + 86_400.0));
        Night::new(self.sunset, sunrise)
    }
}

impl SolarDays {
    /// Picks the solar day whose transit is closest to local noon of `date`.
    fn locate(date: Date, coords: &Coordinates, tz: &TimeZone) -> Result<SolarDays, Error> {
        let (lat, lon) = (coords.latitude(), coords.longitude());
        let noon = tz
            .to_timestamp(date.at(12, 0, 0, 0))
            .map_err(|e| Error::TimeZone(e.to_string()))?;
        let mut base = date;
        let today = SolarDay::new(base, lat, lon);
        let lead_hours =
            (noon.as_second() - utc_start(base)?) as f64 / 3600.0 - today.transit_utc_hours();
        if lead_hours > 12.0 {
            base = base.tomorrow().map_err(|_| Error::UnsupportedDate)?;
        } else if lead_hours < -12.0 {
            base = base.yesterday().map_err(|_| Error::UnsupportedDate)?;
        }
        SolarDays::at(base, lat, lon)
    }

    /// The solar days around `base` at `latitude`, `longitude`.
    fn at(base: Date, latitude: f64, longitude: f64) -> Result<SolarDays, Error> {
        let next = base.tomorrow().map_err(|_| Error::UnsupportedDate)?;
        let prev = base.yesterday().map_err(|_| Error::UnsupportedDate)?;
        Ok(SolarDays {
            yesterday: SolarDay::new(prev, latitude, longitude),
            today: SolarDay::new(base, latitude, longitude),
            tomorrow: SolarDay::new(next, latitude, longitude),
            date: base,
            epoch: utc_start(base)? as f64,
            latitude,
            longitude,
        })
    }

    /// Every event, indexed like [`Prayer`], before adjustment and
    /// rounding, with a polar rule applied when the Sun does not rise or
    /// set on the date.
    fn events(&self, params: &Params, elevation_m: f64) -> [Timed; PRAYERS] {
        let mut out = self.local_events(params, elevation_m);
        let horizon = self.horizon_altitude(params, elevation_m);
        let polar =
            out[Prayer::Sunrise as usize].0.is_err() || out[Prayer::Sunset as usize].0.is_err();
        if !polar {
            return out;
        }
        let substitute = match params.polar {
            PolarRule::Unavailable => None,
            PolarRule::NearestLatitude => self.nearest_latitude(horizon),
            PolarRule::ClosestDay => self.closest_day(horizon),
        };
        if let Some(other) = substitute {
            // Kept at the same distance from solar noon as on the other
            // day or latitude, so the order around Dhuhr holds.
            let shift = self.transit() - other.transit();
            for (i, (event, _)) in other
                .local_events(params, elevation_m)
                .into_iter()
                .enumerate()
            {
                if i != Prayer::Dhuhr as usize {
                    out[i] = (event.map(|t| t + shift), TimeStatus::Polar(params.polar));
                }
            }
        }
        out
    }

    /// The same date at the first latitude, in 0.5° steps toward the
    /// equator, where the Sun rises and sets.
    fn nearest_latitude(&self, horizon: f64) -> Option<SolarDays> {
        let sign = self.latitude.signum();
        (1..)
            .map(|k| self.latitude - sign * 0.5 * f64::from(k))
            .take_while(|lat| lat * sign >= 0.0)
            .filter_map(|lat| SolarDays::at(self.date, lat, self.longitude).ok())
            .find(|d| d.rises_and_sets(horizon))
    }

    /// The nearest date within ±183 days (earlier first on a tie) on which
    /// the Sun rises and sets.
    fn closest_day(&self, horizon: f64) -> Option<SolarDays> {
        (1..=183)
            .flat_map(|k: i64| [-k, k])
            .filter_map(|k| self.date.checked_add(Span::new().days(k)).ok())
            .filter_map(|d| SolarDays::at(d, self.latitude, self.longitude).ok())
            .find(|d| d.rises_and_sets(horizon))
    }

    /// Today's transit, UT seconds.
    fn transit(&self) -> f64 {
        self.epoch + self.today.transit_utc_hours() * 3600.0
    }

    fn rises_and_sets(&self, horizon: f64) -> bool {
        let h = self.horizon_events(horizon);
        h.sunrise.is_ok() && h.sunset.is_ok()
    }

    fn horizon_altitude(&self, params: &Params, elevation_m: f64) -> f64 {
        standard_horizon_deg(
            elevation_m,
            params.elevation.unwrap_or(params.method.elevation),
        )
    }

    /// UT seconds at which the Sun reaches `altitude` on `day` (0h UT at
    /// `epoch`), before or after transit.
    fn at_altitude(day: &SolarDay, epoch: f64, altitude: f64, after_transit: bool) -> Event {
        day.time_at_altitude(altitude, after_transit)
            .map(|h| epoch + h * 3600.0)
            .ok_or(Reason::SunNeverReachesAngle)
    }

    fn horizon_events(&self, horizon: f64) -> Horizon {
        let event = |day: &SolarDay, offset: f64, after_transit: bool| {
            let reason = if day.noon_altitude_deg() < horizon {
                Reason::SunNeverRises
            } else {
                Reason::SunNeverSets
            };
            Self::at_altitude(day, self.epoch + offset, horizon, after_transit).map_err(|_| reason)
        };
        Horizon {
            prev_sunset: event(&self.yesterday, -86_400.0, true),
            sunrise: event(&self.today, 0.0, false),
            sunset: event(&self.today, 0.0, true),
            next_sunrise: event(&self.tomorrow, 86_400.0, false),
        }
    }

    /// Every event at this place and date, indexed like [`Prayer`].
    fn local_events(&self, params: &Params, elevation_m: f64) -> [Timed; PRAYERS] {
        let m = &params.method;
        let computed = |e: Event| (e, TimeStatus::Computed);
        let h = self.horizon_events(self.horizon_altitude(params, elevation_m));
        let dhuhr = Ok(self.transit());
        let asr = match self.today.asr_utc_hours(params.madhab.shadow_factor()) {
            Some(hours) => Ok(self.epoch + hours * 3600.0),
            None if h.sunrise == Err(Reason::SunNeverRises) => Err(Reason::SunNeverRises),
            None => Err(Reason::SunNeverReachesAngle),
        };
        let maghrib = match m.maghrib {
            MaghribRule::Angle(a) => Self::at_altitude(&self.today, self.epoch, -a, true),
            MaghribRule::Interval(minutes) => h.sunset.map(|t| t + f64::from(minutes) * 60.0),
            MaghribRule::Sunset => h.sunset,
        };
        let adjust = total_adjustments(&m.adjustments, &params.extra);
        let minutes = |p: Prayer| f64::from(adjust[p as usize]) * 60.0;
        let fajr = self.fajr(params, &h, Which::Today);
        let next_fajr_raw = self.fajr_raw(params, &h, Which::Tomorrow);
        let next_fajr = self.corrected_fajr(params, &h, Which::Tomorrow, next_fajr_raw);
        // The night for Midnight and the last third runs from sunset to the
        // next Fajr (after any high-latitude correction) or the next sunrise,
        // as shown: with its minute adjustment.
        let night_end = match m.midnight {
            MidnightMode::Standard => next_fajr.0.map(|f| f + minutes(Prayer::Fajr)),
            MidnightMode::SunsetToSunrise => h
                .coming_night()
                .map(|n| n.sunrise + minutes(Prayer::Sunrise)),
        };
        let night = h.sunset.and_then(|s| night_end.map(|f| (s, f - s)));
        let midnight = night.map(|(s, len)| s + len / 2.0);
        let last_third = night.map(|(s, len)| s + len * 2.0 / 3.0);
        // `Automatic` judges Isha against the middle of the raw night, from
        // sunset to the next Fajr before any high-latitude correction (with
        // its minute adjustment, as Midnight), so the judgement does not move
        // when that Fajr itself switches to a portion. Without a raw next
        // Fajr, an Isha interval falls back to the published Midnight; an
        // Isha angle is then past the raw middle (see
        // `high_latitude::isha`). Isha is shown with its minute adjustment,
        // so the shown time is judged.
        let raw_middle = h.sunset.and_then(|s| {
            next_fajr_raw
                .0
                .map(|f| s + (f + minutes(Prayer::Fajr) - s) / 2.0)
        });
        let judge = match (raw_middle, m.isha) {
            (Ok(t), _) => Ok(t),
            (Err(_), IshaRule::Interval { .. }) => midnight,
            (Err(e), IshaRule::Angle(_)) => Err(e),
        };
        let isha_minutes = adjust[Prayer::Isha as usize];
        let isha_limit = judge.map(|t| t - f64::from(isha_minutes) * 60.0);
        let isha = self.isha(params, &h, maghrib, isha_limit);
        let isha = not_before_maghrib(
            isha,
            maghrib,
            adjust[Prayer::Maghrib as usize] - isha_minutes,
        );
        [
            fajr,
            computed(h.sunrise),
            computed(dhuhr),
            computed(asr),
            computed(h.sunset),
            computed(maghrib),
            isha,
            computed(midnight),
            computed(last_third),
        ]
    }

    /// Fajr of today or tomorrow, after the method's high-latitude rule.
    fn fajr(&self, params: &Params, h: &Horizon, which: Which) -> Timed {
        let raw = self.fajr_raw(params, h, which);
        self.corrected_fajr(params, h, which, raw)
    }

    /// `raw` Fajr after the method's high-latitude rule.
    fn corrected_fajr(&self, params: &Params, h: &Horizon, which: Which, raw: Timed) -> Timed {
        let night = match which {
            Which::Today => h.past_night(),
            Which::Tomorrow => h.coming_night(),
        };
        high_latitude::fajr(
            params.method.high_latitude,
            raw,
            night,
            params.method.fajr_angle,
        )
    }

    /// Fajr of today or tomorrow before any high-latitude rule.
    fn fajr_raw(&self, params: &Params, h: &Horizon, which: Which) -> Timed {
        let m = &params.method;
        let (day, offset, sunrise, night) = match which {
            Which::Today => (&self.today, 0.0, h.sunrise, h.past_night()),
            Which::Tomorrow => (&self.tomorrow, 86_400.0, h.next_sunrise, h.coming_night()),
        };
        let angle = Self::at_altitude(day, self.epoch + offset, -m.fajr_angle, false);
        match sunrise {
            Ok(sunrise) if m.seasonal => {
                let date = match which {
                    Which::Today => self.date,
                    Which::Tomorrow => self.next_date(),
                };
                let function = sunrise - moonsighting::fajr_minutes(self.latitude, date) * 60.0;
                moonsighting::combine(Twilight::Fajr, self.latitude, function, angle, night)
            }
            _ => (angle, TimeStatus::Computed),
        }
    }

    /// Isha after the method's high-latitude rule.
    fn isha(&self, params: &Params, h: &Horizon, maghrib: Event, limit: Event) -> Timed {
        let m = &params.method;
        let night = h.coming_night();
        let (raw, angle) = match m.isha {
            IshaRule::Angle(a) => {
                let at = Self::at_altitude(&self.today, self.epoch, -a, true);
                let raw = match h.sunset {
                    Ok(sunset) if m.seasonal => {
                        let minutes =
                            moonsighting::isha_minutes(self.latitude, self.date, params.shafaq);
                        let function = sunset + minutes * 60.0;
                        moonsighting::combine(Twilight::Isha, self.latitude, function, at, night)
                    }
                    _ => (at, TimeStatus::Computed),
                };
                (raw, Some(a))
            }
            IshaRule::Interval {
                minutes,
                ramadan_minutes,
            } => {
                let minutes = match ramadan_minutes {
                    Some(r) if params.ramadan => r,
                    _ => minutes,
                };
                let t = maghrib.map(|t| t + f64::from(minutes) * 60.0);
                ((t, TimeStatus::Computed), None)
            }
        };
        high_latitude::isha(m.high_latitude, raw, night, angle, limit)
    }

    /// The day after `self.date` (the same date if out of range).
    fn next_date(&self) -> Date {
        self.date.tomorrow().unwrap_or(self.date)
    }
}

/// `isha`, moved to Maghrib when a high-latitude rule put it earlier, so the
/// shown Isha is never before the shown Maghrib. `gap_minutes` is Maghrib's
/// minute adjustment less Isha's.
fn not_before_maghrib(isha: Timed, maghrib: Event, gap_minutes: i32) -> Timed {
    match (isha, maghrib) {
        ((Ok(t), status @ TimeStatus::Adjusted(_)), Ok(m)) => {
            let floor = m + f64::from(gap_minutes) * 60.0;
            (Ok(t.max(floor)), status)
        }
        _ => isha,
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
