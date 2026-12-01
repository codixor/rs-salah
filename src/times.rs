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
    /// The adjusted night end precedes sunset.
    NightEndBeforeSunset,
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
    /// civil day. A date skipped entirely by the time zone returns
    /// [`Error::SkippedDate`].
    pub fn compute(
        date: Date,
        coords: &Coordinates,
        tz: &TimeZone,
        params: &Params,
    ) -> Result<PrayerTimes, Error> {
        if !(FIRST_DATE..=LAST_DATE).contains(&date) {
            return Err(Error::UnsupportedDate);
        }
        if params.needs_opt_in() {
            return Err(Error::UnverifiedMethod(params.source()));
        }
        validate(&params.method, &params.extra)?;
        let horizon = standard_horizon_deg(
            coords.elevation_m(),
            params.elevation.unwrap_or(params.method.elevation),
        );
        let noon = local_noon(date, tz)?;
        let day = SolarDays::at(date, coords.latitude(), coords.longitude())?.at_noon(noon)?;
        let mut following = date;
        let next_noon = loop {
            following = following.tomorrow().map_err(|_| Error::UnsupportedDate)?;
            match local_noon(following, tz) {
                Err(Error::SkippedDate(_)) => continue,
                result => break result?,
            }
        };
        let next = day
            .following()?
            .at_noon(next_noon)?
            .resolve(params.polar, horizon);
        let events = day.resolve(params.polar, horizon).events(&next, params);
        let adjust = total_adjustments(&params.method.adjustments, &params.extra);
        let mut times: [Option<ZonedDateTime>; PRAYERS] = Default::default();
        let mut status = [TimeStatus::Computed; PRAYERS];
        let adjusted = keep_order(&events, &adjust);
        for (i, (event, how)) in events.into_iter().enumerate() {
            let zoned = event.and_then(|_| {
                adjusted[i]
                    .and_then(|t| to_zoned(t, params.rounding, tz))
                    .ok_or(Reason::SunNeverReachesAngle)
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

/// The largest minute adjustment allowed for one prayer, method and caller
/// combined.
const MAX_ADJUSTMENT_MINUTES: i32 = 180;

fn validate(m: &MethodParams, extra: &Adjustments) -> Result<(), Error> {
    if total_adjustments(&m.adjustments, extra)
        .iter()
        .any(|a| a.abs() > MAX_ADJUSTMENT_MINUTES)
    {
        return Err(Error::InvalidParams(
            "a prayer's minute adjustments must total at most 180 minutes either way",
        ));
    }
    if let IshaRule::Interval {
        minutes,
        ramadan_minutes,
    } = m.isha
    {
        if minutes > 300 || ramadan_minutes.is_some_and(|r| r > 300) {
            return Err(Error::InvalidParams(
                "Isha interval must be at most 300 minutes",
            ));
        }
    }
    if let MaghribRule::Interval(minutes) = m.maghrib {
        if minutes > 120 {
            return Err(Error::InvalidParams(
                "Maghrib interval must be at most 120 minutes",
            ));
        }
    }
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
    if m.high_latitude == HighLatitudeRule::TwilightAngle
        && (m.fajr_angle > 60.0 || matches!(m.isha, IshaRule::Angle(a) if a > 60.0))
    {
        return Err(Error::InvalidParams(
            "TwilightAngle requires Fajr and Isha angles of at most 60 degrees",
        ));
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

/// Events are calculated at the selected polar reference and translated back
/// onto the requested day's transit. Each day selects its own reference.
struct ResolvedDay {
    solar: SolarDays,
    horizon: Horizon,
    shift: f64,
    polar: Option<PolarRule>,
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
    /// Align this UTC-date estimate with the transit nearest the local noon.
    fn at_noon(self, noon: Timestamp) -> Result<Self, Error> {
        let lead = noon.as_second() as f64 - self.transit();
        if lead > 43_200.0 {
            self.following()
        } else if lead < -43_200.0 {
            Self::at(
                self.date.yesterday().map_err(|_| Error::UnsupportedDate)?,
                self.latitude,
                self.longitude,
            )
        } else {
            Ok(self)
        }
    }

    /// Advance one solar day, reusing the two positions already calculated.
    fn following(&self) -> Result<Self, Error> {
        let date = self.date.tomorrow().map_err(|_| Error::UnsupportedDate)?;
        let after = date.tomorrow().map_err(|_| Error::UnsupportedDate)?;
        Ok(Self {
            date,
            epoch: utc_start(date)? as f64,
            yesterday: self.today,
            today: self.tomorrow,
            tomorrow: SolarDay::new(after, self.latitude, self.longitude),
            latitude: self.latitude,
            longitude: self.longitude,
        })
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

    fn resolve(self, rule: PolarRule, altitude: f64) -> ResolvedDay {
        let horizon = self.horizon_events(altitude);
        if horizon.sunrise.is_err() || horizon.sunset.is_err() {
            let reference = match rule {
                PolarRule::Unavailable => None,
                PolarRule::NearestLatitude => self.nearest_latitude(altitude),
                PolarRule::ClosestDay => self.closest_day(altitude),
            };
            if let Some(solar) = reference {
                return ResolvedDay {
                    shift: self.transit() - solar.transit(),
                    horizon: solar.horizon_events(altitude),
                    solar,
                    polar: Some(rule),
                };
            }
        }
        ResolvedDay {
            solar: self,
            horizon,
            shift: 0.0,
            polar: None,
        }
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

    /// Fajr before the method's high-latitude rule.
    fn fajr_raw(&self, params: &Params, h: &Horizon) -> Timed {
        let m = &params.method;
        let angle = Self::at_altitude(&self.today, self.epoch, -m.fajr_angle, false);
        match h.sunrise {
            Ok(sunrise) if m.seasonal => {
                let function =
                    sunrise - moonsighting::fajr_minutes(self.latitude, self.date) * 60.0;
                moonsighting::combine(
                    Twilight::Fajr,
                    self.latitude,
                    function,
                    angle,
                    h.past_night(),
                )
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
        high_latitude::isha(m.high_latitude, self.latitude, raw, night, angle, limit)
    }
}

impl ResolvedDay {
    fn project(&self, (event, status): Timed) -> Timed {
        (
            event.map(|t| t + self.shift),
            self.polar.map_or(status, TimeStatus::Polar),
        )
    }

    fn computed(&self, event: Event) -> Timed {
        self.project((event, TimeStatus::Computed))
    }

    fn fajr(&self, params: &Params, raw: Timed) -> Timed {
        self.project(high_latitude::fajr(
            params.method.high_latitude,
            self.solar.latitude,
            raw,
            self.horizon.past_night(),
            params.method.fajr_angle,
        ))
    }

    fn events(&self, next: &Self, params: &Params) -> [Timed; PRAYERS] {
        let m = &params.method;
        let solar = &self.solar;
        let h = &self.horizon;
        let adjust = total_adjustments(&m.adjustments, &params.extra);
        let minutes = |p: Prayer| f64::from(adjust[p as usize]) * 60.0;
        let fajr = self.fajr(params, solar.fajr_raw(params, h));
        let sunrise = self.computed(h.sunrise);
        let sunset = self.computed(h.sunset);
        let asr = match solar.today.asr_utc_hours(params.madhab.shadow_factor()) {
            Some(hours) => Ok(solar.epoch + hours * 3600.0),
            None if h.sunrise == Err(Reason::SunNeverRises) => Err(Reason::SunNeverRises),
            None => Err(Reason::SunNeverReachesAngle),
        };
        let maghrib = match m.maghrib {
            MaghribRule::Angle(a) => SolarDays::at_altitude(&solar.today, solar.epoch, -a, true),
            MaghribRule::Interval(minutes) => h.sunset.map(|t| t + f64::from(minutes) * 60.0),
            MaghribRule::Sunset => h.sunset,
        };

        let next_raw = next.solar.fajr_raw(params, &next.horizon);
        let next_fajr = next.fajr(params, next_raw);
        let (end_prayer, end) = match m.midnight {
            MidnightMode::SunsetToFajr => (Prayer::Fajr, next_fajr),
            MidnightMode::SunsetToSunrise => (Prayer::Sunrise, next.computed(next.horizon.sunrise)),
        };
        // Both endpoints use their own day's polar substitution and offsets.
        // All events, including the divisions, are rounded only after calculation.
        let night = sunset.0.and_then(|start| {
            let end = end.0? + minutes(end_prayer);
            if end < start {
                return Err(Reason::NightEndBeforeSunset);
            }
            Ok((start, end - start))
        });
        let night_status = self
            .polar
            .or(next.polar)
            .map_or(TimeStatus::Computed, TimeStatus::Polar);
        let midnight = night.map(|(s, len)| s + len / 2.0);
        let last_third = night.map(|(s, len)| s + len * 2.0 / 3.0);

        // `Automatic` also keeps Isha before the middle of the night to the
        // next Fajr as shown (with its minute adjustment), so the Isha shown
        // never passes Midnight.
        let fajr_middle = sunset.0.and_then(|s| {
            next_fajr
                .0
                .map(|f| s + (f + minutes(Prayer::Fajr) - s) / 2.0)
        });
        let isha_minutes = adjust[Prayer::Isha as usize];
        // The Isha solver takes its limit in the reference day's frame.
        let limit = fajr_middle.map(|t| t - self.shift - f64::from(isha_minutes) * 60.0);
        let isha = not_before_maghrib(
            solar.isha(params, h, maghrib, limit),
            maghrib,
            adjust[Prayer::Maghrib as usize] - isha_minutes,
        );

        [
            fajr,
            sunrise,
            (Ok(solar.transit() + self.shift), TimeStatus::Computed),
            self.computed(asr),
            sunset,
            self.computed(maghrib),
            self.project(isha),
            (midnight, night_status),
            (last_third, night_status),
        ]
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

/// A local-noon anchor on this civil date. Some time zones jump across
/// noon or skip an entire date when their UTC offset changes.
fn local_noon(date: Date, tz: &TimeZone) -> Result<Timestamp, Error> {
    let resolve = |hour| {
        tz.to_timestamp(date.at(hour, 0, 0, 0))
            .map_err(|e| Error::TimeZone(e.to_string()))
    };
    let noon = resolve(12)?;
    if tz.to_datetime(noon).date() == date {
        return Ok(noon);
    }
    let start = resolve(0)?;
    if tz.to_datetime(start).date() == date {
        Ok(start)
    } else {
        Err(Error::SkippedDate(date))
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
/// The day's times in UT seconds with their minute adjustments, where an
/// adjustment never carries a prayer past its neighbour in the day's order
/// (Fajr, sunrise, Dhuhr, Asr, sunset, Maghrib, Isha, Midnight): a negative
/// adjustment stops one minute after the previous time and a positive one
/// one minute before the next (at the neighbour for Maghrib and Isha), but
/// never beyond the unadjusted time. Midnight is measured to the next Fajr
/// as shown, so Isha also stays before the next day's Fajr.
fn keep_order(events: &[Timed; PRAYERS], adjust: &[i32; PRAYERS]) -> [Option<f64>; PRAYERS] {
    const CHAIN: [Prayer; 8] = [
        Prayer::Fajr,
        Prayer::Sunrise,
        Prayer::Dhuhr,
        Prayer::Asr,
        Prayer::Sunset,
        Prayer::Maghrib,
        Prayer::Isha,
        Prayer::Midnight,
    ];
    let raw: [Option<f64>; PRAYERS] = std::array::from_fn(|i| events[i].0.ok());
    let shifted: [Option<f64>; PRAYERS] =
        std::array::from_fn(|i| raw[i].map(|t| t + f64::from(adjust[i]) * 60.0));
    // Times may be equal across Sunset, Maghrib, Isha and Midnight.
    let gap = |later: Prayer| match later {
        Prayer::Maghrib | Prayer::Isha | Prayer::Midnight => 0.0,
        _ => 60.0,
    };
    let mut out = shifted;
    for (k, &p) in CHAIN.iter().enumerate() {
        let i = p as usize;
        let (Some(r), Some(t)) = (raw[i], shifted[i]) else {
            continue;
        };
        if adjust[i] < 0 {
            let floor = CHAIN[..k].iter().rev().find_map(|&q| shifted[q as usize]);
            if let Some(f) = floor.map(|f| f + gap(p)) {
                out[i] = Some(t.max(f.min(r)));
            }
        } else if adjust[i] > 0 {
            let ceil = CHAIN[k + 1..]
                .iter()
                .find_map(|&q| shifted[q as usize].map(|n| (q, n)));
            if let Some(c) = ceil.map(|(q, n)| n - gap(q)) {
                out[i] = Some(t.min(c.max(r)));
            }
        }
    }
    out
}

fn to_zoned(ut_seconds: f64, rounding: Rounding, tz: &TimeZone) -> Option<ZonedDateTime> {
    if !ut_seconds.is_finite() {
        return None;
    }
    let second = ut_seconds.round() as i64;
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
        to_zoned(second as f64, rounding, tz)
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
        let z = to_zoned(t as f64, Rounding::Nearest, &paris).unwrap();
        assert_eq!(z.second(), 0);
    }

    #[test]
    fn non_finite_is_unavailable() {
        assert!(to_zoned(f64::NAN, Rounding::None, &TimeZone::UTC).is_none());
        assert!(to_zoned(f64::INFINITY, Rounding::None, &TimeZone::UTC).is_none());
    }
}
