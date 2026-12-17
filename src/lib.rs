//! Prayer times, Hijri dates and qibla calculations built on `jiff`.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod astro;
mod coords;
/// Offline country pack reader, comparison status and selection policies.
#[cfg(feature = "country-verification")]
pub use rs_boundaries as boundaries;
pub mod crescent;
mod error;
mod high_latitude;
pub mod hijri;
mod method;
mod moonsighting;
#[cfg(feature = "parallel")]
pub mod parallel;
mod params;
mod qibla;
mod schedule;
mod times;

pub use coords::Coordinates;
pub use error::Error;
pub use method::{Basis, IshaRule, MaghribRule, Method, MethodParams, MidnightMode};
pub use params::{Adjustments, HighLatitudeRule, Madhab, Params, PolarRule, Rounding, Shafaq};
pub use qibla::{Qibla, qibla};
pub use schedule::{days, days_with_ramadan};
pub use times::{Prayer, PrayerTimes, Reason, TimeStatus};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
