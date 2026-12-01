//! Calculation parameters chosen by the caller.

use crate::method::{Method, MethodParams};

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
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
    /// No correction, then one seventh only where it is needed: Fajr when
    /// it is missing or falls in the first half of its night, Isha when it
    /// is missing or not before the middle of the uncorrected night (sunset
    /// to the next Fajr before any correction, with its minute adjustment;
    /// an Isha angle with no such Fajr counts as past it). Both judgements
    /// use uncorrected times only, so each prayer switches once into the
    /// portion and once back per season. Replaced times report
    /// `Adjusted(SeventhOfNight)`. Midnight and the last third still run
    /// from sunset to the corrected next Fajr as shown.
    Automatic,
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
#[derive(Debug, Clone, Copy, PartialEq)]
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
}

impl Params {
    /// Defaults for `method`: Shafi Asr, nearest-minute rounding, not
    /// Ramadan, no extra adjustments, the method's elevation setting,
    /// polar times unavailable and general shafaq.
    pub fn new(method: Method) -> Params {
        Params {
            method: method.params(),
            madhab: Madhab::Shafi,
            rounding: Rounding::Nearest,
            ramadan: false,
            extra: Adjustments::ZERO,
            elevation: None,
            polar: PolarRule::Unavailable,
            shafaq: Shafaq::General,
        }
    }
}
