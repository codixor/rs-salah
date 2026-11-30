#![allow(clippy::unwrap_used)]
use rs_salah::{Coordinates, Error};

#[test]
fn coords_validation() {
    assert_eq!(Coordinates::new(91.0, 0.0), Err(Error::InvalidCoordinates));
    assert_eq!(Coordinates::new(-90.5, 0.0), Err(Error::InvalidCoordinates));
    assert_eq!(
        Coordinates::new(f64::NAN, 0.0),
        Err(Error::InvalidCoordinates)
    );
    assert_eq!(
        Coordinates::new(0.0, f64::NAN),
        Err(Error::InvalidCoordinates)
    );
    assert_eq!(
        Coordinates::new(f64::INFINITY, 0.0),
        Err(Error::InvalidCoordinates)
    );
    assert_eq!(
        Coordinates::new(0.0, f64::NEG_INFINITY),
        Err(Error::InvalidCoordinates)
    );

    for lon in [180.0, -180.0, 540.0] {
        let c = Coordinates::new(0.0, lon).unwrap();
        assert_eq!(c.longitude(), 180.0, "lon {lon}");
    }
    let c = Coordinates::new(21.4225, 39.8262).unwrap();
    assert_eq!(
        (c.latitude(), c.longitude(), c.elevation_m()),
        (21.4225, 39.8262, 0.0)
    );
    assert_eq!(Coordinates::new(0.0, 190.0).unwrap().longitude(), -170.0);

    assert_eq!(
        Coordinates::new(0.0, 0.0).unwrap().with_elevation(f64::NAN),
        Err(Error::InvalidElevation)
    );
    assert_eq!(
        Coordinates::new(0.0, 0.0)
            .unwrap()
            .with_elevation(f64::INFINITY),
        Err(Error::InvalidElevation)
    );
    let low = Coordinates::new(31.5, 35.5)
        .unwrap()
        .with_elevation(-430.0)
        .unwrap();
    assert_eq!(low.elevation_m(), -430.0);
}

#[test]
fn error_display() {
    assert!(!Error::InvalidParams("x").to_string().is_empty());
    assert!(Error::TimeZone("bad".into()).to_string().contains("bad"));
    let _: &dyn std::error::Error = &Error::UnsupportedDate;
}
