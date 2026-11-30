//! Prayer times and qibla calculations built on `jiff`.
#![forbid(unsafe_code)]

mod astro;
mod coords;
mod error;
mod high_latitude;
mod method;
mod moonsighting;
mod params;
mod qibla;
mod schedule;
mod times;

pub use coords::Coordinates;
pub use error::Error;
pub use method::{IshaRule, MaghribRule, Method, MethodParams, MidnightMode};
pub use params::{Adjustments, HighLatitudeRule, Madhab, Params, PolarRule, Rounding, Shafaq};
pub use qibla::{Qibla, qibla};
pub use schedule::days;
pub use times::{Prayer, PrayerTimes, Reason, TimeStatus};
