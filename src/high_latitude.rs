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

/// The latitude, in degrees north or south, up to which `Automatic` bounds
/// Fajr and Isha by the middle of the night.
pub(crate) const AUTOMATIC_MIDDLE_TO_DEG: f64 = 43.0;

/// The latitude, in degrees north or south, from which `Automatic` bounds
/// Fajr and Isha by one seventh of the night.
pub(crate) const AUTOMATIC_SEVENTH_FROM_DEG: f64 = 48.0;

/// The fraction of the night `rule` allows at `latitude`, for a twilight of
/// `angle_deg`, and the rule a replaced time reports.
///
/// `Automatic` is the middle of the night up to 43°, one seventh from 48°,
/// and a fraction that falls linearly from one to the other in between, so
/// two places a short distance apart never get times hours apart. In that
/// band a replaced time reports `Automatic` itself.
fn bound(
    rule: HighLatitudeRule,
    latitude: f64,
    angle_deg: Option<f64>,
) -> Option<(f64, HighLatitudeRule)> {
    const MIDDLE: f64 = 0.5;
    const SEVENTH: f64 = 1.0 / 7.0;
    match rule {
        HighLatitudeRule::None => None,
        HighLatitudeRule::MiddleOfNight => Some((MIDDLE, rule)),
        HighLatitudeRule::SeventhOfNight => Some((SEVENTH, rule)),
        HighLatitudeRule::TwilightAngle => angle_deg.map(|a| (a / 60.0, rule)),
        HighLatitudeRule::Automatic | HighLatitudeRule::AutomaticUnblended => {
            let lat = latitude.abs();
            Some(if lat >= AUTOMATIC_SEVENTH_FROM_DEG {
                (SEVENTH, HighLatitudeRule::SeventhOfNight)
            } else if lat <= AUTOMATIC_MIDDLE_TO_DEG || rule == HighLatitudeRule::AutomaticUnblended
            {
                (MIDDLE, HighLatitudeRule::MiddleOfNight)
            } else {
                let along = (lat - AUTOMATIC_MIDDLE_TO_DEG)
                    / (AUTOMATIC_SEVENTH_FROM_DEG - AUTOMATIC_MIDDLE_TO_DEG);
                (MIDDLE + (SEVENTH - MIDDLE) * along, rule)
            })
        }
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
    let Some((p, rule)) = bound(rule, latitude, Some(angle_deg)) else {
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
/// shown, less Isha's minute adjustment. Under `Automatic`, Isha is also
/// kept before it, so the Isha shown never passes Midnight.
pub(crate) fn isha(
    rule: HighLatitudeRule,
    latitude: f64,
    raw: Timed,
    night: Result<Night, Reason>,
    angle_deg: Option<f64>,
    limit: Option<f64>,
) -> Timed {
    let Ok(night) = night else { return raw };
    let cap_at_midnight = rule.limits_isha_to_midnight();
    let Some((p, rule)) = bound(rule, latitude, angle_deg) else {
        return raw;
    };
    let mut bound = night.first(p);
    if cap_at_midnight {
        if let Some(limit) = limit {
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
