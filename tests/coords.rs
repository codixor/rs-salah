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
    for bad in [1e9, 10_000.5, -500.5] {
        assert_eq!(
            Coordinates::new(0.0, 0.0).unwrap().with_elevation(bad),
            Err(Error::InvalidElevation),
            "{bad}"
        );
    }
    assert!(
        Coordinates::new(0.0, 0.0)
            .unwrap()
            .with_elevation(8_849.0)
            .is_ok()
    );
}

#[test]
fn error_display() {
    assert!(!Error::InvalidParams("x").to_string().is_empty());
    assert!(Error::TimeZone("bad".into()).to_string().contains("bad"));
    let _: &dyn std::error::Error = &Error::UnsupportedDate;
}

#[test]
fn in_range_longitudes_round_trip_exactly() {
    for lon in [
        10.1815,
        -73.5673,
        179.9999,
        -179.9999,
        0.1 + 0.2,
        151.2093,
        -0.1278,
    ] {
        assert_eq!(
            Coordinates::new(0.0, lon).unwrap().longitude(),
            lon,
            "{lon}"
        );
    }
    // A sweep of arbitrary values: none may be perturbed by the wrap.
    for i in 0..36_000 {
        let lon = -179.995 + f64::from(i) * 0.009_999_7;
        assert_eq!(
            Coordinates::new(0.0, lon).unwrap().longitude(),
            lon,
            "{lon}"
        );
    }
}

#[test]
fn poles_are_accepted() {
    assert_eq!(Coordinates::new(90.0, 0.0).unwrap().latitude(), 90.0);
    assert_eq!(Coordinates::new(-90.0, 0.0).unwrap().latitude(), -90.0);
}

#[test]
fn huge_finite_longitudes_wrap_before_shifting_the_range() {
    let huge = 2.0_f64.powi(60);
    for (longitude, expected) in [
        (huge, 136.0),
        (-huge, -136.0),
        (f64::MAX, 128.0),
        (-f64::MAX, -128.0),
    ] {
        assert_eq!(
            Coordinates::new(0.0, longitude).unwrap().longitude(),
            expected
        );
    }
}

#[cfg(feature = "country-verification")]
#[test]
fn compare_normalized_prayer_coordinates_without_inferring_an_authority() {
    use rs_salah::boundaries::{Boundaries, CountryPolicy, CountryStatus};
    let map =
        Boundaries::from_bytes(include_bytes!("../examples/geoip_prayers/countries.cbx")).unwrap();
    let point = Coordinates::new(25., 415.)
        .unwrap()
        .with_elevation(100.)
        .unwrap();
    let e = point.assess_country(&map, Some("AE")).unwrap();
    assert_eq!(e.select(CountryPolicy::RequireAgreement), Some("AE"));
    let missing = point.assess_country(&map, None).unwrap();
    assert_eq!(missing.status, CountryStatus::NoProvider);
    assert_eq!(missing.select(CountryPolicy::RequireAgreement), None);
    assert_eq!(missing.select(CountryPolicy::Boundary), Some("AE"));
}
