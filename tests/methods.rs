//! The method table against the authorities' own published timetables.
//!
//! `official_tables` computes every day of every `tests/data/official/*.json`
//! file with the file's method id, location, time zone and Asr school, at
//! elevation 0, and compares each published prayer. Computed times are
//! unrounded seconds; published times are HH:MM (taken as HH:MM:00), so a
//! perfect match still differs by up to a minute depending on how the
//! authority rounds. `stated` methods must match within 60 s; every other
//! timetable must match its recorded per-day residual within 30 s.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use jiff::civil::Date;
use jiff::tz::TimeZone;
use rs_salah::{Basis, Coordinates, Madhab, Method, Params, Prayer, PrayerTimes, Rounding};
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

/// Methods whose values the authority states and which match its own
/// timetable: every published time within 60 s. Every other timetable is
/// held to its golden residual (below). Bases are listed in `SOURCES.md`.
const STATED: &[&str] = &["egypt", "kazakhstan", "switzerland"];

/// Allowed drift from a golden residual, in seconds.
const GOLDEN_SLACK: i64 = 30;

/// The golden residuals of a non-`stated` timetable: per day and column,
/// rs-salah (unrounded) minus published, in seconds, from
/// `tests/data/official/residuals/<id>.json`. Regenerate them after a
/// deliberate change with `fit_official golden` (see the doc comment of
/// `examples/fit_official.rs`), and update `SOURCES.md` from
/// `fit_official check`.
fn golden(id: &str) -> Option<Value> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/official/residuals")
        .join(format!("{id}.json"));
    let text = std::fs::read_to_string(path).ok()?;
    Some(serde_json::from_str(&text).unwrap())
}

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
        let stated = STATED.contains(&id);
        let golden = golden(id);
        if stated == golden.is_some() {
            failures.push(format!(
                "{id}: needs exactly one of STATED or a golden file"
            ));
            continue;
        }
        let loc = &v["location"];
        let coords = Coordinates::new(
            loc["latitude"].as_f64().unwrap(),
            loc["longitude"].as_f64().unwrap(),
        )
        .unwrap();
        let zone = TimeZone::get(loc["timezone"].as_str().unwrap()).unwrap();
        let mut params = Params::new(method).allow_unverified();
        params.rounding = Rounding::None;
        params.madhab = match v["asr"].as_str().unwrap() {
            "hanafi" => Madhab::Hanafi,
            _ => Madhab::Shafi,
        };
        for (n, day) in v["days"].as_array().unwrap().iter().enumerate() {
            let date: Date = day["date"].as_str().unwrap().parse().unwrap();
            params.ramadan = day["ramadan"].as_bool().unwrap_or(false);
            let times = PrayerTimes::compute(date, &coords, &zone, &params).unwrap();
            for (key, prayer) in &COLUMNS {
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
                let (target, slack) = match &golden {
                    None => (0, 60),
                    Some(g) => {
                        let row = &g["days"][n];
                        assert_eq!(row["date"], day["date"], "{id}: golden out of step");
                        match row[*key].as_i64() {
                            Some(r) => (r, GOLDEN_SLACK),
                            None => {
                                failures.push(format!("{id} {date} {key}: no golden residual"));
                                continue;
                            }
                        }
                    }
                };
                if (diff - target).abs() > slack {
                    failures.push(format!(
                        "{id} {date} {key}: {diff:+} s (published {hhmm}, expected {target:+} ± {slack} s)"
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
fn stated_rows_have_timetables() {
    let ids: Vec<String> = official_files()
        .iter()
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    for id in STATED {
        assert!(ids.iter().any(|f| f == id), "{id}: no timetable file");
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

/// Every method id used by downstream apps (preset keys and aliases).
const DOWNSTREAM_IDS: &[&str] = &[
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
fn downstream_ids_resolve() {
    for id in DOWNSTREAM_IDS {
        assert!(Method::from_id(id).is_some(), "{id}");
    }
    assert_eq!(Method::from_id("none"), Some(Method::Custom));
    assert_eq!(Method::from_id("egyptian"), Some(Method::Egypt));
    assert_eq!(Method::from_id("umm_al_qura"), Some(Method::UmmAlQura));
}

/// The rows of the `SOURCES.md` method table: id, basis and residual columns.
fn sources_rows() -> Vec<(String, String, String)> {
    let text =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("SOURCES.md")).unwrap();
    text.lines()
        .filter(|l| l.starts_with("| ") && !l.starts_with("| id "))
        .map(|l| {
            let cells: Vec<&str> = l.split(" | ").collect();
            let id = cells[0].trim_start_matches("| ").to_owned();
            (id, cells[4].to_owned(), cells[6].to_owned())
        })
        .collect()
}

/// `Method::basis` agrees with the basis and residual columns of
/// `SOURCES.md`, and every poor fit warns in its rustdoc.
#[test]
fn basis_matches_sources() {
    let rows = sources_rows();
    assert_eq!(rows.len(), Method::ALL.len() - 1, "every method but custom");
    let src = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/method.rs"))
        .unwrap();
    let mut poor = 0;
    for (id, basis, residual) in rows {
        let method = Method::from_id(&id).unwrap_or_else(|| panic!("{id}"));
        let expected = if basis.starts_with("unverified") {
            Basis::Unverified
        } else if residual.contains("**poor**") {
            Basis::FittedPoor
        } else if basis.starts_with("stated") && !basis.contains("+ fitted") {
            Basis::Stated
        } else if basis.contains("fitted") {
            Basis::Fitted
        } else {
            panic!("{id}: unknown basis {basis}")
        };
        assert_eq!(method.basis(), expected, "{id}");
        if expected == Basis::FittedPoor {
            poor += 1;
            assert!(
                has_poor_fit_warning(&src, method),
                "{id}: rustdoc has no poor-fit warning"
            );
        }
    }
    assert_eq!(poor, 18);
    assert_eq!(Method::Custom.basis(), Method::Mwl.basis());
}

fn has_poor_fit_warning(source: &str, method: Method) -> bool {
    let variant = format!("{method:?},");
    let mut warned = false;
    for line in source.lines().map(str::trim) {
        if line == variant {
            return warned;
        }
        if let Some(doc) = line.strip_prefix("///") {
            warned |= doc.contains("Poor fit");
        } else {
            warned = false;
        }
    }
    false
}

#[test]
fn poor_fit_warning_belongs_to_its_variant_with_lf_or_crlf() {
    for newline in ["\n", "\r\n"] {
        let src = [
            "pub enum Method {",
            "    /// Poor fit.",
            "    /// Details.",
            "    Tajikistan,",
            "    /// Another method.",
            "    London,",
            "}",
        ]
        .join(newline);
        assert!(has_poor_fit_warning(&src, Method::Tajikistan));
        assert!(!has_poor_fit_warning(&src, Method::London));
    }
}

/// FittedPoor and Unverified methods need an explicit opt-in; the others,
/// and caller-defined parameters, do not.
#[test]
fn unverified_methods_need_opt_in() {
    use rs_salah::{Basis, Error, MethodParams};
    let coords = Coordinates::new(50.7753, 6.0839).unwrap();
    let zone = TimeZone::get("Europe/Berlin").unwrap();
    let d = jiff::civil::date(2026, 6, 1);
    let mut gated = 0;
    for &method in Method::ALL {
        let plain = PrayerTimes::compute(d, &coords, &zone, &Params::new(method));
        let opted =
            PrayerTimes::compute(d, &coords, &zone, &Params::new(method).allow_unverified());
        assert!(opted.is_ok(), "{method:?}");
        if matches!(method.basis(), Basis::FittedPoor | Basis::Unverified) {
            gated += 1;
            assert_eq!(plain.unwrap_err(), Error::UnverifiedMethod(method));
        } else {
            assert!(plain.is_ok(), "{method:?}");
        }
    }
    assert_eq!(gated, 30);
    let custom = Params::custom(Method::Aachen.params());
    assert_eq!(custom.source(), Method::Custom);
    assert!(PrayerTimes::compute(d, &coords, &zone, &custom).is_ok());
    let built = Params::custom(MethodParams::new(18.0, rs_salah::IshaRule::Angle(17.0)));
    assert_eq!(built.method, Method::Mwl.params());
}
