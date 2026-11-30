//! Prayer times and qibla calculations built on `jiff`.
#![forbid(unsafe_code)]

mod astro;
mod coords;
mod error;

pub use coords::Coordinates;
pub use error::Error;
