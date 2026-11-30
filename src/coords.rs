//! Geographic coordinates.

use crate::Error;

/// A validated location: latitude, longitude and elevation above sea level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coordinates {
    latitude: f64,
    longitude: f64,
    elevation_m: f64,
}

impl Coordinates {
    /// Creates coordinates at sea level. Latitude must be within [-90, 90];
    /// longitude may be any finite value and is normalised to (-180, 180].
    pub fn new(latitude: f64, longitude: f64) -> Result<Self, Error> {
        if !(latitude.is_finite() && longitude.is_finite()) || latitude.abs() > 90.0 {
            return Err(Error::InvalidCoordinates);
        }
        let longitude = if longitude > -180.0 && longitude <= 180.0 {
            longitude
        } else {
            let wrapped = (longitude + 180.0).rem_euclid(360.0) - 180.0;
            if wrapped == -180.0 { 180.0 } else { wrapped }
        };
        Ok(Self {
            latitude,
            longitude,
            elevation_m: 0.0,
        })
    }

    /// Returns these coordinates with the given elevation in metres.
    pub fn with_elevation(mut self, metres: f64) -> Result<Self, Error> {
        if !metres.is_finite() {
            return Err(Error::InvalidElevation);
        }
        self.elevation_m = metres;
        Ok(self)
    }

    /// Latitude in degrees, positive north.
    pub fn latitude(&self) -> f64 {
        self.latitude
    }

    /// Longitude in degrees, positive east, in (-180, 180].
    pub fn longitude(&self) -> f64 {
        self.longitude
    }

    /// Elevation above sea level in metres.
    pub fn elevation_m(&self) -> f64 {
        self.elevation_m
    }
}
