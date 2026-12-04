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
        let remainder = longitude % 360.0;
        let longitude = if remainder <= -180.0 {
            remainder + 360.0
        } else if remainder > 180.0 {
            remainder - 360.0
        } else {
            remainder
        };
        Ok(Self {
            latitude,
            longitude,
            elevation_m: 0.0,
        })
    }

    /// Returns these coordinates with the given elevation in metres, from
    /// -500 (below the Dead Sea shore) to 10,000 (above every summit).
    /// Below sea level the horizon dip is zero.
    pub fn with_elevation(mut self, metres: f64) -> Result<Self, Error> {
        if !(-500.0..=10_000.0).contains(&metres) {
            return Err(Error::InvalidElevation);
        }
        self.elevation_m = metres;
        Ok(self)
    }

    /// Compare a country label with the geometry at these prayer coordinates.
    ///
    /// Use `CountryPolicy::RequireAgreement` for a suggested country only when
    /// the provider matches one unambiguous country. A community may follow
    /// another authority. This comparison never changes the clock or method.
    ///
    /// # Errors
    /// Propagates errors from the local boundary reader.
    #[cfg(feature = "country-verification")]
    pub fn assess_country<'a>(
        &self,
        map: &'a crate::boundaries::Boundaries,
        provider: Option<&'a str>,
    ) -> Result<crate::boundaries::CountryEvidence<'a>, crate::boundaries::Error> {
        map.assess(self.latitude, self.longitude, provider)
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
