//! Prayer times and qibla calculations built on `jiff`.
#![forbid(unsafe_code)]

#[allow(dead_code)] // wired into the public API by Task 4
mod astro;
mod coords;
mod error;

pub use coords::Coordinates;
pub use error::Error;
