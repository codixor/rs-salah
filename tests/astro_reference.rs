//! Reference checks for the crate-internal solar position and event code.
//!
//! The `astro` module is crate-private, so it is compiled into this test
//! crate directly; it only depends on `jiff` and its own submodules.
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[allow(dead_code)]
#[path = "../src/astro/mod.rs"]
mod astro;

use astro::events::{SolarDay, standard_horizon_deg};
use astro::sun::sun_position;
use jiff::civil::{Date, date};
use proptest::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Reference {
    source: String,
    altitude_deg: f64,
    rows: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    place: String,
    lat: f64,
    lon: f64,
    date: String,
    sunrise_utc_h: f64,
    solar_noon_utc_h: f64,
    sunset_utc_h: f64,
}

#[test]
fn meeus_example_25a() {
    // Meeus example 25.a: 1992 October 13.0 TD = JDE 2448908.5.
    let sun = sun_position(2_448_908.5);
    assert!(
        (sun.right_ascension_deg - 198.38083).abs() < 0.01,
        "RA {}",
        sun.right_ascension_deg
    );
    assert!(
        (sun.declination_deg - -7.78507).abs() < 0.01,
        "dec {}",
        sun.declination_deg
    );
}

#[test]
fn meeus_example_12a_sidereal() {
    // Meeus example 12.a: 1987 April 10, 0h UT, apparent sidereal time
    // 13h10m46.1351s = 197.692230°.
    let sun = sun_position(2_446_895.5);
    assert!(
        (sun.apparent_sidereal_deg - 197.692230).abs() < 0.001,
        "theta {}",
        sun.apparent_sidereal_deg
    );
}

#[test]
fn standard_horizon() {
    assert_eq!(standard_horizon_deg(400.0, false), -0.833);
    assert_eq!(standard_horizon_deg(-30.0, true), -0.833);
    assert!((standard_horizon_deg(400.0, true) - (-0.833 - 0.0347 * 20.0)).abs() < 1e-12);
}

#[test]
fn noaa_reference() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/sun_reference.json"
    ))
    .unwrap();
    let reference: Reference = serde_json::from_str(&text).unwrap();
    assert!(reference.source.contains("NOAA"));
    assert_eq!(reference.rows.len(), 42);
    let mut worst = 0.0_f64;
    for row in &reference.rows {
        let day: Date = row.date.parse().unwrap();
        let tolerance_s = if row.lat.abs() > 60.0 { 60.0 } else { 30.0 };
        let solar = SolarDay::new(day, row.lat, row.lon);
        let rise = solar
            .time_at_altitude(reference.altitude_deg, false)
            .unwrap();
        let set = solar
            .time_at_altitude(reference.altitude_deg, true)
            .unwrap();
        let checks = [
            ("sunrise", rise, row.sunrise_utc_h),
            ("noon", solar.transit_utc_hours(), row.solar_noon_utc_h),
            ("sunset", set, row.sunset_utc_h),
        ];
        for (what, got, want) in checks {
            let err_s = (got - want).abs() * 3600.0;
            worst = worst.max(err_s);
            assert!(
                err_s <= tolerance_s,
                "{} {} {what}: got {got:.6} h, NOAA {want:.6} h, off {err_s:.1} s",
                row.place,
                row.date
            );
        }
    }
    eprintln!("noaa_reference worst difference: {worst:.1} s");
}

#[test]
fn extreme_dates() {
    for day in [date(1900, 1, 1), date(2200, 12, 31)] {
        let solar = SolarDay::new(day, 36.8065, 10.1815);
        let noon = solar.transit_utc_hours();
        let rise = solar.time_at_altitude(-0.833, false).unwrap();
        let set = solar.time_at_altitude(-0.833, true).unwrap();
        let asr = solar.asr_utc_hours(1.0).unwrap();
        for v in [noon, rise, set, asr] {
            assert!(v.is_finite(), "{day}: {v}");
        }
        assert!(rise < noon && noon < asr && asr < set, "{day}: order");
    }
}

#[test]
fn asr_shadow_factors_are_ordered() {
    let solar = SolarDay::new(date(2026, 6, 21), 36.8065, 10.1815);
    let shafii = solar.asr_utc_hours(1.0).unwrap();
    let hanafi = solar.asr_utc_hours(2.0).unwrap();
    assert!(solar.transit_utc_hours() < shafii && shafii < hanafi);
}

#[test]
fn polar_night_has_no_sunrise() {
    // Longyearbyen, 78.2° N, at the December solstice.
    let solar = SolarDay::new(date(2026, 12, 21), 78.2232, 15.6267);
    assert_eq!(solar.time_at_altitude(-0.833, false), None);
    assert!(solar.transit_utc_hours().is_finite());
}

proptest! {
    // No regression file: this test crate has no lib.rs for proptest to anchor on.
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn never_nan(
        lat in -89.9_f64..=89.9,
        lon in -180.0_f64..=180.0,
        year in 1900_i16..=2200,
        month in 1_i8..=12,
        day in 1_i8..=28,
        altitude in -20.0_f64..=0.0,
        after_transit in any::<bool>(),
        shadow in 1.0_f64..=2.0,
    ) {
        let solar = SolarDay::new(date(year, month, day), lat, lon);
        let in_range = |v: f64| v.is_finite() && (-24.0..=48.0).contains(&v);
        prop_assert!(in_range(solar.transit_utc_hours()));
        if let Some(v) = solar.time_at_altitude(altitude, after_transit) {
            prop_assert!(in_range(v), "time_at_altitude {}", v);
        }
        if let Some(v) = solar.asr_utc_hours(shadow) {
            prop_assert!(in_range(v), "asr {}", v);
        }
    }
}
