//! Error type for the crate.

use std::fmt;

/// Errors returned by `rs-salah`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Latitude or longitude is not finite, or latitude is outside [-90, 90].
    InvalidCoordinates,
    /// Elevation is not finite or outside -500 to 10,000 m.
    InvalidElevation,
    /// The date is outside the supported range (1900-01-01 to 2200-12-31).
    UnsupportedDate,
    /// The time zone skipped this entire civil date.
    SkippedDate(jiff::civil::Date),
    /// A calculation parameter is invalid; the message says which.
    InvalidParams(&'static str),
    /// A time zone could not be resolved.
    TimeZone(String),
    /// The method needs [`Params::allow_unverified`](crate::Params::allow_unverified):
    /// its values miss its authority's timetable by more than 5 min, or no
    /// official source was reachable. See [`Method::basis`](crate::Method::basis).
    UnverifiedMethod(crate::Method),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCoordinates => f.write_str("invalid coordinates"),
            Self::InvalidElevation => f.write_str("invalid elevation"),
            Self::UnsupportedDate => {
                f.write_str("date outside the supported range 1900-01-01..=2200-12-31")
            }
            Self::SkippedDate(date) => write!(f, "the time zone skipped {date}"),
            Self::InvalidParams(why) => write!(f, "invalid parameters: {why}"),
            Self::TimeZone(why) => write!(f, "time zone error: {why}"),
            Self::UnverifiedMethod(m) => write!(
                f,
                "method {} is not verified against an official timetable; opt in with Params::allow_unverified",
                m.id()
            ),
        }
    }
}

impl std::error::Error for Error {}
