//! Calculation methods: the published rules of each authority, as data.
//!
//! Each row's source is recorded in `SOURCES.md`.

use crate::params::{Adjustments, HighLatitudeRule};

/// How Isha is found.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum IshaRule {
    /// The Sun's centre this many degrees below the horizon after sunset.
    Angle(f64),
    /// A fixed interval after Maghrib, with an optional interval for Ramadan.
    Interval {
        /// Minutes after Maghrib.
        minutes: u16,
        /// Minutes after Maghrib during Ramadan, when it differs.
        ramadan_minutes: Option<u16>,
    },
}

/// How Maghrib is found.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum MaghribRule {
    /// Maghrib is at sunset.
    Sunset,
    /// The Sun's centre this many degrees below the horizon after sunset.
    Angle(f64),
    /// A fixed number of minutes after sunset.
    Interval(u16),
}

/// How the night is measured for Midnight and the last third.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MidnightMode {
    /// From sunset to the next Fajr.
    Standard,
    /// Ja'fari midnight; until Task 7's sourced rule lands it behaves as `Standard`.
    Jafari,
}

/// The parameters a method defines.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MethodParams {
    /// Fajr: degrees of the Sun's centre below the horizon.
    pub fajr_angle: f64,
    /// Isha rule.
    pub isha: IshaRule,
    /// Maghrib rule.
    pub maghrib: MaghribRule,
    /// The method's own per-prayer minute adjustments.
    pub adjustments: Adjustments,
    /// Whether sunrise and sunset include the horizon dip for elevation.
    pub elevation: bool,
    /// Default high-latitude rule.
    pub high_latitude: HighLatitudeRule,
    /// How the night is measured for Midnight and the last third.
    pub midnight: MidnightMode,
    /// Fajr and Isha from the Moonsighting Committee's seasonal functions of
    /// latitude and day of the year, combined with the Fajr angle and an
    /// Isha angle as the committee describes. Only the Moonsighting
    /// Committee method sets it; `Params::shafaq` picks the Isha variant.
    pub seasonal: bool,
}

/// A calculation method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Method {
    /// Muslim World League.
    Mwl,
    /// Egyptian General Authority of Survey.
    Egypt,
    /// University of Islamic Sciences, Karachi.
    Karachi,
    /// Islamic Society of North America.
    Isna,
    /// Umm al-Qura University, Makkah.
    UmmAlQura,
    /// Moonsighting Committee Worldwide: seasonal Fajr and Isha.
    MoonsightingCommittee,
    /// Caller-defined: starts from the MWL parameters; edit `Params::method`.
    Custom,
}

impl Method {
    /// Every method, in table order.
    pub const ALL: &'static [Method] = &[
        Method::Mwl,
        Method::Egypt,
        Method::Karachi,
        Method::Isna,
        Method::UmmAlQura,
        Method::MoonsightingCommittee,
        Method::Custom,
    ];

    /// The method's parameters.
    pub fn params(self) -> MethodParams {
        let angles = |fajr_angle, isha| MethodParams {
            fajr_angle,
            isha: IshaRule::Angle(isha),
            ..BASE
        };
        match self {
            Method::Mwl | Method::Custom => angles(18.0, 17.0),
            Method::Egypt => angles(19.5, 17.5),
            Method::Karachi => angles(18.0, 18.0),
            Method::Isna => angles(15.0, 15.0),
            Method::UmmAlQura => MethodParams {
                fajr_angle: 18.5,
                isha: IshaRule::Interval {
                    minutes: 90,
                    ramadan_minutes: Some(120),
                },
                ..BASE
            },
            // moonsighting.com/how-we.html: Zuhr 5 min after zenith, Maghrib
            // 3 min after sunset; Fajr and Isha are compared with 18°.
            Method::MoonsightingCommittee => MethodParams {
                fajr_angle: 18.0,
                isha: IshaRule::Angle(18.0),
                adjustments: Adjustments {
                    dhuhr: 5,
                    maghrib: 3,
                    ..Adjustments::ZERO
                },
                high_latitude: HighLatitudeRule::None,
                seasonal: true,
                ..BASE
            },
        }
    }

    /// A stable identifier, e.g. `"umm_al_qura"`.
    pub fn id(self) -> &'static str {
        match self {
            Method::Mwl => "mwl",
            Method::Egypt => "egypt",
            Method::Karachi => "karachi",
            Method::Isna => "isna",
            Method::UmmAlQura => "umm_al_qura",
            Method::MoonsightingCommittee => "moonsighting",
            Method::Custom => "custom",
        }
    }

    /// The method with this identifier.
    pub fn from_id(id: &str) -> Option<Method> {
        Method::ALL.iter().copied().find(|m| m.id() == id)
    }
}

/// Fields shared by the seeded methods.
const BASE: MethodParams = MethodParams {
    fajr_angle: 18.0,
    isha: IshaRule::Angle(17.0),
    maghrib: MaghribRule::Sunset,
    adjustments: Adjustments::ZERO,
    elevation: false,
    high_latitude: HighLatitudeRule::Automatic,
    midnight: MidnightMode::Standard,
    seasonal: false,
};
