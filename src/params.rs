//! Calculation parameters chosen by the caller.

use crate::method::{Basis, Method, MethodParams};

/// Asr school: the shadow factor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Madhab {
    /// Shafi'i, Maliki and Hanbali: shadow factor 1.
    Shafi,
    /// Hanafi: shadow factor 2.
    Hanafi,
}

impl Madhab {
    /// The shadow factor for Asr.
    pub fn shadow_factor(self) -> f64 {
        match self {
            Madhab::Shafi => 1.0,
            Madhab::Hanafi => 2.0,
        }
    }
}

/// How times are rounded to the minute, in local wall-clock time. Times are
/// first taken to the nearest second.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Rounding {
    /// :30 s and above round up, below round down.
    Nearest,
    /// Any seconds round up to the next minute.
    Up,
    /// Seconds are kept.
    None,
}

/// Per-prayer adjustments in minutes.
///
/// Build one with [`Adjustments::new`] or start from [`Adjustments::ZERO`]
/// and set fields; new fields may be added in later versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub struct Adjustments {
    /// Fajr.
    pub fajr: i16,
    /// Sunrise.
    pub sunrise: i16,
    /// Dhuhr.
    pub dhuhr: i16,
    /// Asr.
    pub asr: i16,
    /// Maghrib.
    pub maghrib: i16,
    /// Isha.
    pub isha: i16,
}

impl Adjustments {
    /// Adjustments in minutes for Fajr, sunrise, Dhuhr, Asr, Maghrib and Isha.
    pub const fn new(
        fajr: i16,
        sunrise: i16,
        dhuhr: i16,
        asr: i16,
        maghrib: i16,
        isha: i16,
    ) -> Self {
        Adjustments {
            fajr,
            sunrise,
            dhuhr,
            asr,
            maghrib,
            isha,
        }
    }

    /// No adjustment.
    pub const ZERO: Adjustments = Adjustments {
        fajr: 0,
        sunrise: 0,
        dhuhr: 0,
        asr: 0,
        maghrib: 0,
        isha: 0,
    };
}

/// Correction for Fajr and Isha at high latitudes.
///
/// A portion rule bounds Fajr to the last part of the night that ends at
/// its sunrise, and Isha to the first part of the night that starts at its
/// sunset (each night measured from sunset to the next sunrise). A time
/// replaced by a rule reports [`TimeStatus::Adjusted`](crate::TimeStatus).
///
/// A rule never puts Isha before Maghrib: when the portion ends before
/// Maghrib (a Maghrib angle or a negative Isha adjustment in a short
/// night), Isha is held at Maghrib as shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HighLatitudeRule {
    /// No correction.
    None,
    /// Fajr and Isha bounded by half the night. Midnight and the last
    /// third are measured to the corrected Fajr, which is itself the middle
    /// of the night, so on days this rule adjusts they come before Isha.
    /// That is inherent to the rule and not corrected.
    MiddleOfNight,
    /// Fajr and Isha bounded by one seventh of the night.
    SeventhOfNight,
    /// Fajr and Isha bounded by angle/60 of the night. Fajr and Isha
    /// angles above 60 degrees are invalid with this rule. An Isha interval
    /// has no angle and is left as is.
    TwilightAngle,
    /// A portion of the night chosen by latitude (north or south): the
    /// middle of the night up to 43°, one seventh from 48°, and a fraction
    /// that falls linearly from one half to one seventh in between. It is
    /// applied every day like the fixed rules: Fajr no earlier and Isha no
    /// later than the bound. Isha is also kept no later than Midnight. When
    /// Maghrib is later than Midnight, Isha is unavailable
    /// ([`crate::Reason::MaghribAfterMidnight`]). Times move smoothly
    /// through the year and from one latitude to the next. Replaced times
    /// report `Adjusted(MiddleOfNight)` up to 43°, `Adjusted(SeventhOfNight)`
    /// from 48° and `Adjusted(Automatic)` in between.
    Automatic,
    /// The automatic rule from 0.1.0, used by [`Method::Fribourg`]: half
    /// the night below 48° and one seventh at or above 48° north or south.
    /// Isha has the same Midnight limit as [`Self::Automatic`]. A corrected
    /// time reports the fixed rule used at that latitude.
    AutomaticUnblended,
}

impl HighLatitudeRule {
    pub(crate) fn limits_isha_to_midnight(self) -> bool {
        matches!(self, Self::Automatic | Self::AutomaticUnblended)
    }
}

/// What to do when the Sun never rises or never sets on the date.
///
/// The substitute times keep their distance from the date's own Dhuhr, which
/// is always the real one; they report [`TimeStatus::Polar`](crate::TimeStatus).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PolarRule {
    /// Report the times as unavailable.
    Unavailable,
    /// Use the nearest latitude, in 0.5° steps toward the equator on the
    /// same meridian, where the Sun rises and sets on the date.
    NearestLatitude,
    /// Use the closest date, within ±183 days (the earlier on a tie), on
    /// which the Sun rises and sets.
    ClosestDay,
}

/// Twilight variant for the Moonsighting Committee method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Shafaq {
    /// The committee's general rule (published).
    General,
    /// Red twilight (fitted to the committee's timetable).
    Ahmer,
    /// White twilight (fitted to the committee's timetable).
    Abyad,
}

/// Everything a calculation needs besides date, place and time zone.
///
/// Start from [`Params::new`] (a named method) or [`Params::custom`], then
/// set fields; new fields may be added in later versions.
///
/// Methods whose [`Basis`] is [`Basis::FittedPoor`] or [`Basis::Unverified`]
/// need [`Params::allow_unverified`]: without it,
/// [`PrayerTimes::compute`](crate::PrayerTimes::compute) returns
/// [`Error::UnverifiedMethod`](crate::Error::UnverifiedMethod). The check
/// goes by the method named in [`Params::new`], not by the values: it is a
/// reminder, not a guarantee. Replacing [`Params::method`] afterwards keeps
/// the original name and its check, and values passed to
/// [`Params::custom`] are never checked.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Params {
    /// The method's parameters; editable.
    pub method: MethodParams,
    /// Asr school.
    pub madhab: Madhab,
    /// Rounding of the output.
    pub rounding: Rounding,
    /// Whether the date is in Ramadan (Isha intervals that differ in Ramadan).
    pub ramadan: bool,
    /// The caller's adjustments, added to the method's.
    pub extra: Adjustments,
    /// Elevation dip on or off; `None` uses the method's default.
    pub elevation: Option<bool>,
    /// Polar day and night handling.
    pub polar: PolarRule,
    /// Twilight variant (Moonsighting Committee only).
    pub shafaq: Shafaq,
    source: Method,
    unverified_allowed: bool,
}

impl Params {
    /// Defaults for `method`: Shafi Asr, nearest-minute rounding, not
    /// Ramadan, no extra adjustments, the method's elevation setting,
    /// polar times unavailable and general shafaq.
    pub fn new(method: Method) -> Params {
        let mut params = Params::custom(method.params());
        params.source = method;
        params
    }

    /// The same defaults for caller-defined method parameters. The result
    /// reports [`Method::Custom`] and needs no opt-in.
    pub fn custom(method: MethodParams) -> Params {
        Params {
            method,
            madhab: Madhab::Shafi,
            rounding: Rounding::Nearest,
            ramadan: false,
            extra: Adjustments::ZERO,
            elevation: None,
            polar: PolarRule::Unavailable,
            shafaq: Shafaq::General,
            source: Method::Custom,
            unverified_allowed: false,
        }
    }

    /// Accept a method whose values miss its authority's timetable by more
    /// than 5 min ([`Basis::FittedPoor`]) or have no reachable official
    /// source ([`Basis::Unverified`]). Check `SOURCES.md` first.
    pub fn allow_unverified(mut self) -> Params {
        self.unverified_allowed = true;
        self
    }

    /// The named method these parameters came from ([`Method::Custom`] for
    /// [`Params::custom`]).
    pub fn source(&self) -> Method {
        self.source
    }

    /// Whether the source method needs [`Params::allow_unverified`] and
    /// has not been given it.
    pub(crate) fn needs_opt_in(&self) -> bool {
        !self.unverified_allowed
            && matches!(self.source.basis(), Basis::FittedPoor | Basis::Unverified)
    }
}
