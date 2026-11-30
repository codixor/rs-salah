//! Fajr and Isha corrections for high latitudes.
//!
//! The night for these portions runs from sunset to the next sunrise: for
//! Fajr the night that ends at its sunrise, for Isha the night that starts
//! at its sunset. Times are UT seconds since the Unix epoch.

use crate::params::HighLatitudeRule;
use crate::times::{Event, Reason, TimeStatus, Timed};

/// A night: sunset and the next sunrise, UT seconds.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Night {
    pub(crate) sunset: f64,
    pub(crate) sunrise: f64,
}

impl Night {
    /// The night from `sunset` to `sunrise`, when both exist.
    pub(crate) fn new(sunset: Event, sunrise: Event) -> Result<Night, Reason> {
        Ok(Night {
            sunset: sunset?,
            sunrise: sunrise?,
        })
    }

    fn length(self) -> f64 {
        self.sunrise - self.sunset
    }

    /// The middle of the night.
    pub(crate) fn middle(self) -> f64 {
        self.sunset + self.length() / 2.0
    }

    /// The last `fraction` of the night begins here.
    pub(crate) fn last(self, fraction: f64) -> f64 {
        self.sunrise - self.length() * fraction
    }

    /// The first `fraction` of the night ends here.
    pub(crate) fn first(self, fraction: f64) -> f64 {
        self.sunset + self.length() * fraction
    }
}

/// The fraction of the night a rule allows, for a twilight of `angle_deg`.
fn portion(rule: HighLatitudeRule, angle_deg: Option<f64>) -> Option<f64> {
    match rule {
        HighLatitudeRule::MiddleOfNight => Some(0.5),
        HighLatitudeRule::SeventhOfNight => Some(1.0 / 7.0),
        HighLatitudeRule::TwilightAngle => angle_deg.map(|a| a / 60.0),
        HighLatitudeRule::None | HighLatitudeRule::Automatic => None,
    }
}

/// Fajr after `rule`. `raw` is the uncorrected Fajr, `night` the night it
/// ends and `angle_deg` the Fajr angle.
pub(crate) fn fajr(
    rule: HighLatitudeRule,
    raw: Timed,
    night: Result<Night, Reason>,
    angle_deg: f64,
) -> Timed {
    let Ok(night) = night else { return raw };
    if rule == HighLatitudeRule::Automatic {
        // Missing, or in the first half of the night where it would meet Isha.
        return match raw.0 {
            Ok(t) if t >= night.middle() => raw,
            _ => seventh(night.last(1.0 / 7.0)),
        };
    }
    let Some(p) = portion(rule, Some(angle_deg)) else {
        return raw;
    };
    let bound = night.last(p);
    match raw.0 {
        Ok(t) if t >= bound => raw,
        _ => (Ok(bound), TimeStatus::Adjusted(rule)),
    }
}

/// Isha after `rule`. `raw` is the uncorrected Isha, `night` the night it
/// starts, `angle_deg` the Isha angle (if Isha is an angle) and `limit` the
/// time `Automatic` judges Isha against, less Isha's minute adjustment (so
/// the Isha that is shown is judged).
///
/// `limit` is the middle of the raw night, from sunset to the next Fajr
/// before any correction. It does not depend on whether that Fajr is itself
/// replaced, so over a season Isha switches to the portion once and back
/// once. When the raw next Fajr is missing, an Isha angle has already passed
/// that middle and takes the portion; an Isha interval is judged against the
/// published Midnight instead.
pub(crate) fn isha(
    rule: HighLatitudeRule,
    raw: Timed,
    night: Result<Night, Reason>,
    angle_deg: Option<f64>,
    limit: Event,
) -> Timed {
    let Ok(night) = night else { return raw };
    if rule == HighLatitudeRule::Automatic {
        // Missing, or not before the middle of the raw night.
        return match (raw.0, limit) {
            (Ok(t), Ok(m)) if t < m => raw,
            (Ok(_), Err(_)) if angle_deg.is_none() => raw,
            _ => seventh(night.first(1.0 / 7.0)),
        };
    }
    let Some(p) = portion(rule, angle_deg) else {
        return raw;
    };
    let bound = night.first(p);
    match raw.0 {
        Ok(t) if t <= bound => raw,
        _ => (Ok(bound), TimeStatus::Adjusted(rule)),
    }
}

/// `t`, as set by the seventh of the night.
pub(crate) fn seventh(t: f64) -> Timed {
    (
        Ok(t),
        TimeStatus::Adjusted(HighLatitudeRule::SeventhOfNight),
    )
}
