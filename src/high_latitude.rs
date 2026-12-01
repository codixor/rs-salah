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

    /// The last `fraction` of the night begins here.
    pub(crate) fn last(self, fraction: f64) -> f64 {
        self.sunrise - self.length() * fraction
    }

    /// The first `fraction` of the night ends here.
    pub(crate) fn first(self, fraction: f64) -> f64 {
        self.sunset + self.length() * fraction
    }
}

/// The latitude, in degrees north or south, from which `Automatic` bounds
/// Fajr and Isha by one seventh of the night instead of its middle.
pub(crate) const AUTOMATIC_SEVENTH_FROM_DEG: f64 = 48.0;

/// The fixed rule `rule` stands for at `latitude`.
fn resolve(rule: HighLatitudeRule, latitude: f64) -> HighLatitudeRule {
    match rule {
        HighLatitudeRule::Automatic if latitude.abs() >= AUTOMATIC_SEVENTH_FROM_DEG => {
            HighLatitudeRule::SeventhOfNight
        }
        HighLatitudeRule::Automatic => HighLatitudeRule::MiddleOfNight,
        other => other,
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

/// Fajr after `rule` at `latitude`: no earlier than the start of the rule's
/// last portion of the night it ends. `raw` is the uncorrected Fajr and
/// `angle_deg` the Fajr angle.
pub(crate) fn fajr(
    rule: HighLatitudeRule,
    latitude: f64,
    raw: Timed,
    night: Result<Night, Reason>,
    angle_deg: f64,
) -> Timed {
    let Ok(night) = night else { return raw };
    let rule = resolve(rule, latitude);
    let Some(p) = portion(rule, Some(angle_deg)) else {
        return raw;
    };
    let bound = night.last(p);
    match raw.0 {
        Ok(t) if t >= bound => raw,
        _ => (Ok(bound), TimeStatus::Adjusted(rule)),
    }
}

/// Isha after `rule` at `latitude`: no later than the end of the rule's first
/// portion of the night it starts. `raw` is the uncorrected Isha and
/// `angle_deg` the Isha angle (if Isha is an angle).
///
/// `limit` is the middle of the night from sunset to the next Fajr as
/// shown, less Isha's minute adjustment. When `Automatic` stands for the
/// middle of the night, Isha is also kept before it, so the Isha shown never
/// passes Midnight. Without that Fajr the middle of the night is used.
pub(crate) fn isha(
    rule: HighLatitudeRule,
    latitude: f64,
    raw: Timed,
    night: Result<Night, Reason>,
    angle_deg: Option<f64>,
    limit: Event,
) -> Timed {
    let Ok(night) = night else { return raw };
    let automatic = rule == HighLatitudeRule::Automatic;
    let rule = resolve(rule, latitude);
    let Some(p) = portion(rule, angle_deg) else {
        return raw;
    };
    let mut bound = night.first(p);
    if automatic && rule == HighLatitudeRule::MiddleOfNight {
        if let Ok(limit) = limit {
            bound = bound.min(limit);
        }
    }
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
