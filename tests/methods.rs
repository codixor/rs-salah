//! The method table against the authorities' own published timetables.
//!
//! `official_tables` computes every day of every `tests/data/official/*.json`
//! file with the file's method id, location, time zone and Asr school, at
//! elevation 0, and compares each published prayer. Computed times are
//! unrounded seconds; published times are HH:MM (taken as HH:MM:00), so a
//! perfect match still differs by up to a minute depending on how the
//! authority rounds.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use jiff::civil::Date;
use jiff::tz::TimeZone;
use rs_salah::{Coordinates, Madhab, Method, Params, Prayer, PrayerTimes, Rounding};
use serde_json::Value;

/// Published columns compared, with the engine's time for each.
const COLUMNS: [(&str, Prayer); 7] = [
    ("fajr", Prayer::Fajr),
    ("sunrise", Prayer::Sunrise),
    ("dhuhr", Prayer::Dhuhr),
    ("asr", Prayer::Asr),
    ("maghrib", Prayer::Maghrib),
    ("isha", Prayer::Isha),
    ("midnight", Prayer::Midnight),
];

/// How a method's values were obtained; see `SOURCES.md`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Basis {
    /// The authority states the values: every time within 60 s.
    Stated,
    /// Within the recorded maximum residual + 30 s, per column: values
    /// fitted to the timetable, stated values with fitted offsets, or
    /// stated values whose timetable differs by more than 60 s on some days
    /// (for example a stated high-latitude rule the engine does not model).
    Residual,
}

/// Tolerance in seconds per column (fajr, sunrise, dhuhr, asr, maghrib,
/// isha, midnight). The maximum residuals behind the `Fitted` rows are
/// recorded in `SOURCES.md`; regenerate them with
/// `cargo run --release --example fit_official -- check tests/data/official/*.json`.
const TOLERANCE: &[(&str, Basis, [i64; 7])] = &[
    (
        "aachen",
        Basis::Residual,
        [6267, 117, 104, 149, 179, 6459, 60],
    ),
    (
        "austria",
        Basis::Residual,
        [5944, 92, 73, 126, 152, 2793, 60],
    ),
    ("azrou", Basis::Residual, [60, 78, 62, 65, 70, 61, 60]),
    ("belgium", Basis::Residual, [571, 89, 62, 114, 90, 1393, 60]),
    (
        "birmingham",
        Basis::Residual,
        [2730, 81, 72, 84, 98, 691, 60],
    ),
    (
        "blackburn",
        Basis::Residual,
        [1760, 78, 60, 94, 73, 471, 60],
    ),
    ("calgary", Basis::Residual, [983, 80, 64, 64, 76, 76, 60]),
    ("czech", Basis::Residual, [144, 153, 131, 117, 160, 190, 60]),
    (
        "dordrecht",
        Basis::Residual,
        [626, 209, 90, 117, 157, 696, 60],
    ),
    ("dubai", Basis::Residual, [78, 88, 75, 83, 87, 90, 60]),
    ("egypt", Basis::Stated, [60, 60, 60, 60, 60, 60, 60]),
    (
        "eindhoven",
        Basis::Residual,
        [3013, 120, 91, 122, 121, 3882, 60],
    ),
    ("emirates", Basis::Residual, [82, 86, 78, 87, 72, 78, 158]),
    (
        "fribourg",
        Basis::Residual,
        [198, 120, 86, 120, 121, 861, 60],
    ),
    ("jordan", Basis::Residual, [71, 76, 78, 83, 78, 73, 60]),
    ("karachi", Basis::Residual, [70, 63, 65, 79, 72, 71, 60]),
    ("kazakhstan", Basis::Stated, [60, 60, 60, 60, 60, 60, 60]),
    ("london", Basis::Residual, [1834, 89, 83, 91, 85, 1253, 60]),
    (
        "luxembourg",
        Basis::Residual,
        [81, 85, 80, 117, 123, 140, 60],
    ),
    ("lyon", Basis::Residual, [168, 120, 90, 104, 158, 121, 60]),
    ("makkah", Basis::Residual, [89, 89, 90, 97, 90, 90, 60]),
    ("malaysia", Basis::Residual, [95, 74, 71, 94, 102, 89, 60]),
    (
        "mississauga",
        Basis::Residual,
        [813, 83, 61, 71, 90, 791, 60],
    ),
    ("montreal", Basis::Residual, [60, 63, 60, 112, 61, 67, 60]),
    ("morocco", Basis::Residual, [60, 63, 60, 70, 60, 60, 60]),
    ("moscow", Basis::Residual, [457, 61, 80, 73, 63, 1114, 60]),
    (
        "munchen",
        Basis::Residual,
        [1942, 135, 62, 138, 162, 1242, 60],
    ),
    (
        "nurnberg",
        Basis::Residual,
        [1044, 140, 79, 152, 182, 836, 60],
    ),
    ("oman", Basis::Residual, [66, 86, 79, 96, 110, 96, 60]),
    (
        "orleans",
        Basis::Residual,
        [611, 877, 60, 1116, 355, 355, 60],
    ),
    ("paris", Basis::Residual, [176, 63, 60, 86, 60, 60, 60]),
    (
        "potsdam",
        Basis::Residual,
        [1468, 95, 92, 120, 164, 1663, 60],
    ),
    ("qatar", Basis::Residual, [72, 66, 60, 62, 108, 108, 60]),
    ("rotterdam", Basis::Residual, [73, 81, 76, 90, 95, 80, 60]),
    ("singapore", Basis::Residual, [82, 86, 88, 134, 88, 71, 60]),
    (
        "southkorea",
        Basis::Residual,
        [149, 101, 92, 97, 85, 87, 60],
    ),
    ("switzerland", Basis::Stated, [60, 60, 60, 60, 60, 60, 60]),
    (
        "tajikistan",
        Basis::Residual,
        [801, 60, 60, 1465, 201, 201, 60],
    ),
    ("tehran", Basis::Residual, [60, 60, 60, 60, 60, 60, 60]),
    ("toulouse", Basis::Residual, [81, 74, 67, 113, 386, 237, 60]),
    ("turkey", Basis::Residual, [66, 71, 68, 108, 125, 133, 60]),
    ("windsor", Basis::Residual, [93, 86, 66, 81, 104, 108, 60]),
];

/// Columns a timetable publishes that are not astronomical times.
const EXCLUDED: &[(&str, &str)] = &[
    // Orléans: Dhuhr is a fixed 13:30 / 14:30.
    ("orleans", "dhuhr"),
];

fn parse_hhmm(s: &str) -> (i8, i8) {
    let (h, m) = s.split_once(':').unwrap();
    (h.trim().parse().unwrap(), m.trim().parse().unwrap())
}

/// The published time as Unix seconds; Isha and midnight before noon are
/// on the next day.
fn published(zone: &TimeZone, date: Date, key: &str, hhmm: &str) -> i64 {
    let (h, m) = parse_hhmm(hhmm);
    let date = if matches!(key, "isha" | "midnight") && h < 12 {
        date.tomorrow().unwrap()
    } else {
        date
    };
    zone.to_timestamp(date.at(h, m, 0, 0)).unwrap().as_second()
}

fn official_files() -> Vec<std::path::PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/official");
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    files
}

#[test]
fn official_tables() {
    let mut failures = Vec::new();
    let mut compared = 0;
    for path in official_files() {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let id = v["id"].as_str().unwrap();
        let Some(method) = Method::from_id(id) else {
            failures.push(format!("{id}: no method with this id"));
            continue;
        };
        let Some(&(_, basis, tolerance)) = TOLERANCE.iter().find(|(t, ..)| *t == id) else {
            failures.push(format!("{id}: no tolerance row"));
            continue;
        };
        let loc = &v["location"];
        let coords = Coordinates::new(
            loc["latitude"].as_f64().unwrap(),
            loc["longitude"].as_f64().unwrap(),
        )
        .unwrap();
        let zone = TimeZone::get(loc["timezone"].as_str().unwrap()).unwrap();
        let mut params = Params::new(method);
        params.rounding = Rounding::None;
        params.madhab = match v["asr"].as_str().unwrap() {
            "hanafi" => Madhab::Hanafi,
            _ => Madhab::Shafi,
        };
        for day in v["days"].as_array().unwrap() {
            let date: Date = day["date"].as_str().unwrap().parse().unwrap();
            params.ramadan = day["ramadan"].as_bool().unwrap_or(false);
            let times = PrayerTimes::compute(date, &coords, &zone, &params).unwrap();
            for (i, (key, prayer)) in COLUMNS.iter().enumerate() {
                let Some(hhmm) = day[*key].as_str() else {
                    continue;
                };
                if EXCLUDED.contains(&(id, *key)) {
                    continue;
                }
                compared += 1;
                let expected = published(&zone, date, key, hhmm);
                let Some(t) = times.get(*prayer) else {
                    failures.push(format!("{id} {date} {key}: not computed"));
                    continue;
                };
                let diff = t.timestamp().as_second() - expected;
                if diff.abs() > tolerance[i] {
                    failures.push(format!(
                        "{id} {date} {key}: {diff:+} s (published {hhmm}, tolerance {} s, {basis:?})",
                        tolerance[i]
                    ));
                }
            }
        }
    }
    assert!(compared > 5000, "only {compared} times compared");
    assert!(
        failures.is_empty(),
        "{} mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn tolerance_rows_match_files() {
    let ids: Vec<String> = official_files()
        .iter()
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    for (id, basis, tolerance) in TOLERANCE {
        assert!(ids.iter().any(|f| f == id), "{id}: no timetable file");
        if *basis == Basis::Stated {
            assert!(tolerance.iter().all(|&t| t == 60), "{id}: stated is 60 s");
        }
        assert!(tolerance.iter().all(|&t| t >= 60), "{id}: below 60 s");
    }
    assert_ne!(Method::from_id("custom"), None);
    assert!(
        !ids.iter().any(|f| f == "custom"),
        "custom has no timetable"
    );
}

#[test]
fn ids_round_trip() {
    for &m in Method::ALL {
        assert_eq!(Method::from_id(m.id()), Some(m), "{}", m.id());
    }
    let mut ids: Vec<_> = Method::ALL.iter().map(|m| m.id()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), Method::ALL.len(), "ids are unique");
    assert_eq!(Method::from_id("nope"), None);
}

/// Every method id the Zed app offers today (its preset keys and aliases).
const ZED_IDS: &[&str] = &[
    "mwl",
    "custom",
    "none",
    "morocco",
    "azrou",
    "algeria",
    "sudan",
    "makkah",
    "egypt",
    "karachi",
    "tunisia",
    "turkey",
    "malaysia",
    "malaysia2",
    "indonesia",
    "palestine",
    "oman",
    "omanMuscat",
    "kazakhstan",
    "tajikistan",
    "emirates",
    "jordan",
    "kuwait",
    "qatar",
    "libya",
    "syria",
    "iraq",
    "maldives",
    "moscow",
    "blackburn",
    "london",
    "birmingham",
    "aachen",
    "munchen",
    "potsdam",
    "nurnberg",
    "austria",
    "belgium",
    "luxembourg",
    "czech",
    "switzerland",
    "fribourg",
    "uoif",
    "paris",
    "toulouse",
    "lyon",
    "orleans",
    "isna",
    "montreal",
    "windsor",
    "calgary",
    "mississauga",
    "southkorea",
    "rotterdam",
    "dordrecht",
    "eindhoven",
    "dubai",
    "north_america",
    "egyptian",
    "umm_al_qura",
    "singapore",
    "tehran",
    "jafari",
    "moonsighting",
];

#[test]
fn zed_ids_resolve() {
    for id in ZED_IDS {
        assert!(Method::from_id(id).is_some(), "{id}");
    }
    assert_eq!(Method::from_id("none"), Some(Method::Custom));
    assert_eq!(Method::from_id("egyptian"), Some(Method::Egypt));
    assert_eq!(Method::from_id("umm_al_qura"), Some(Method::UmmAlQura));
}
