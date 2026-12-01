//! Fits a method's parameters to an authority's official timetable, and
//! checks the current method table against it. Development tool only.
//!
//! The model is rs-salah's own engine. For each timetable the tool searches,
//! in 0.1° steps, the Fajr angle and the Isha angle (or, when the timetable
//! shows a fixed Maghrib-to-Isha gap, that interval in minutes), the
//! high-latitude rule and optionally a Maghrib angle. For each candidate it
//! takes the whole-minute offset per prayer that minimises the squared
//! residual (the rounded mean), and keeps the candidate with the smallest
//! sum of squares. Residuals compare unrounded computed seconds with the
//! published HH:MM.
//!
//! ```text
//! cargo run --release --example fit_official -- check FILE...
//! cargo run --release --example fit_official -- fit [--keep-angles] [--maghrib-angle] FILE...
//! ```
//!
//! Common flags: `--max-offset=N` bounds the fitted Fajr and Isha offsets
//! (default 30 min); `--skip=dhuhr,...` ignores those columns (e.g. a fixed
//! administrative Dhuhr); `--days` prints each day's residuals in seconds
//! (fajr, sunrise, dhuhr, asr, maghrib, isha, sunset, midnight).
//!
//! `check` evaluates `Method::from_id(<file id>)` unchanged and prints, per
//! prayer, the maximum and median |residual| in seconds.
//! `golden` writes `tests/data/official/residuals/<id>.json`: for every
//! published time, rs-salah (unrounded) minus published, in seconds, with the
//! current method table. `tests/methods.rs` holds every non-`stated` row to
//! its golden residual ± 30 s. Regenerate after a deliberate change:
//!
//! ```text
//! cargo run --release --example fit_official -- golden $(ls tests/data/official/*.json | grep -v orleans)
//! cargo run --release --example fit_official -- golden --skip=dhuhr tests/data/official/orleans.json
//! ```
//! `fit` starts from the file's method when it exists (MWL otherwise);
//! `--keep-angles` keeps that method's angles and Isha rule and fits only the
//! high-latitude rule and the offsets (for `stated` methods); `--maghrib-angle` also searches a Maghrib
//! angle from 0.5° to 6°.
//!
//! Files use the format of `tests/data/official/*.json`. A day object may
//! carry `"ramadan": true`.

use std::process::ExitCode;

use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use rs_salah::{
    Adjustments, Coordinates, HighLatitudeRule, IshaRule, Madhab, MaghribRule, Method,
    MethodParams, Params, Prayer, PrayerTimes, Rounding,
};
use serde_json::Value;

/// The published columns compared, with the engine's event for each.
const COLUMNS: [(&str, Prayer); 8] = [
    ("fajr", Prayer::Fajr),
    ("sunrise", Prayer::Sunrise),
    ("dhuhr", Prayer::Dhuhr),
    ("asr", Prayer::Asr),
    ("maghrib", Prayer::Maghrib),
    ("isha", Prayer::Isha),
    ("sunset", Prayer::Sunset),
    ("midnight", Prayer::Midnight),
];
const FAJR: usize = 0;
const SUNRISE: usize = 1;
const DHUHR: usize = 2;
const ASR: usize = 3;
const MAGHRIB: usize = 4;
const ISHA: usize = 5;

const RULES: [HighLatitudeRule; 6] = [
    HighLatitudeRule::Automatic,
    HighLatitudeRule::None,
    HighLatitudeRule::MiddleOfNight,
    HighLatitudeRule::SeventhOfNight,
    HighLatitudeRule::TwilightAngle,
    HighLatitudeRule::AutomaticUnblended,
];

struct Day {
    date: Date,
    ramadan: bool,
    /// Published instants in Unix seconds, indexed like `COLUMNS`.
    published: [Option<i64>; 8],
}

struct Table {
    id: String,
    coords: Coordinates,
    zone: TimeZone,
    madhab: Madhab,
    days: Vec<Day>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(mode) = args.first() else {
        eprintln!("usage: fit_official check|golden|fit [--keep-angles] [--maghrib-angle] FILE...");
        return ExitCode::FAILURE;
    };
    let keep_angles = args.iter().any(|a| a == "--keep-angles");
    let maghrib_angle = args.iter().any(|a| a == "--maghrib-angle");
    let per_day = args.iter().any(|a| a == "--days");
    let skip: Vec<&str> = args
        .iter()
        .filter_map(|a| a.strip_prefix("--skip="))
        .flat_map(|s| s.split(','))
        .collect();
    let files = args.iter().skip(1).filter(|a| !a.starts_with("--"));
    for file in files {
        let table = match load(file, &skip) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{file}: {e}");
                return ExitCode::FAILURE;
            }
        };
        match mode.as_str() {
            "check" => match Method::from_id(&table.id) {
                Some(m) => report(&table, &m.params(), "check", per_day),
                None => println!("{}: no method with this id", table.id),
            },
            "golden" => match Method::from_id(&table.id) {
                Some(m) => {
                    if let Err(e) = golden(&table, m) {
                        eprintln!("{}: {e}", table.id);
                        return ExitCode::FAILURE;
                    }
                }
                None => println!("{}: no method with this id", table.id),
            },
            "fit" => {
                let start = Method::from_id(&table.id).unwrap_or(Method::Mwl).params();
                let fitted = fit(&table, start, keep_angles, maghrib_angle);
                report(&table, &fitted, "fit", per_day);
            }
            _ => {
                eprintln!("unknown mode {mode}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

/// Loads a timetable; columns named in `skip` are ignored.
fn load(path: &str, skip: &[&str]) -> Result<Table, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let id = v["id"].as_str().ok_or("missing id")?.to_string();
    let loc = &v["location"];
    let lat = loc["latitude"].as_f64().ok_or("missing latitude")?;
    let lon = loc["longitude"].as_f64().ok_or("missing longitude")?;
    let coords = Coordinates::new(lat, lon).map_err(|e| format!("{e:?}"))?;
    let zone_name = loc["timezone"].as_str().ok_or("missing timezone")?;
    let zone = TimeZone::get(zone_name).map_err(|e| e.to_string())?;
    let madhab = match v["asr"].as_str() {
        Some("hanafi") => Madhab::Hanafi,
        _ => Madhab::Shafi,
    };
    let mut days = Vec::new();
    for d in v["days"].as_array().ok_or("missing days")? {
        let date: Date = d["date"]
            .as_str()
            .ok_or("missing date")?
            .parse()
            .map_err(|e: jiff::Error| e.to_string())?;
        let mut published = [None; 8];
        for (i, (key, _)) in COLUMNS.iter().enumerate() {
            if skip.contains(key) {
                continue;
            }
            if let Some(s) = d[*key].as_str() {
                published[i] = Some(instant(&zone, date, key, s)?);
            }
        }
        days.push(Day {
            date,
            ramadan: d["ramadan"].as_bool().unwrap_or(false),
            published,
        });
    }
    Ok(Table {
        id,
        coords,
        zone,
        madhab,
        days,
    })
}

/// The published "HH:MM" as Unix seconds. Isha and midnight before noon
/// belong to the next day.
fn instant(zone: &TimeZone, date: Date, key: &str, hhmm: &str) -> Result<i64, String> {
    let (h, m) = hhmm.split_once(':').ok_or(format!("bad time {hhmm}"))?;
    let h: i8 = h.trim().parse().map_err(|_| format!("bad time {hhmm}"))?;
    let m: i8 = m.trim().parse().map_err(|_| format!("bad time {hhmm}"))?;
    let mut date = date;
    if matches!(key, "isha" | "midnight") && h < 12 {
        date = date.tomorrow().map_err(|e| e.to_string())?;
    }
    let dt: DateTime = date.at(h, m, 0, 0);
    let ts = zone.to_timestamp(dt).map_err(|e| e.to_string())?;
    Ok(ts.as_second())
}

/// Computed minus published, in seconds, before the method's own offsets,
/// indexed like `COLUMNS`; `None` where either side is missing.
fn raw_residuals(table: &Table, method: &MethodParams) -> Vec<[Option<f64>; 8]> {
    let mut bare = *method;
    bare.adjustments = Adjustments::ZERO;
    table
        .days
        .iter()
        .map(|day| {
            let mut params = Params::new(Method::Custom);
            params.method = bare;
            params.madhab = table.madhab;
            params.rounding = Rounding::None;
            params.ramadan = day.ramadan;
            let times = PrayerTimes::compute(day.date, &table.coords, &table.zone, &params).ok();
            let mut out = [None; 8];
            for (i, (_, prayer)) in COLUMNS.iter().enumerate() {
                let computed = times.as_ref().and_then(|t| t.get(*prayer));
                if let (Some(c), Some(p)) = (computed, day.published[i]) {
                    out[i] = Some((c.timestamp().as_second() - p) as f64);
                }
            }
            out
        })
        .collect()
}

/// Penalty per squared minute of a Fajr or Isha offset, per day, in s².
/// An offset and the angle can trade against each other; this keeps the
/// offset at zero unless the timetable needs one.
const OFFSET_PENALTY: f64 = 15.0 * 15.0;

/// The residuals of column `col`; `None` when a published time has no
/// computed one.
fn column(table: &Table, raw: &[[Option<f64>; 8]], col: usize) -> Option<Vec<f64>> {
    let mut values = Vec::new();
    for (day, r) in table.days.iter().zip(raw) {
        match (day.published[col], r[col]) {
            (Some(_), Some(v)) => values.push(v),
            (Some(_), None) => return None,
            _ => {}
        }
    }
    Some(values)
}

/// The whole-minute offset that minimises the squared residual (the
/// rounded mean), and that sum of squares; infinite when a published time
/// has no computed one.
fn best_offset(table: &Table, raw: &[[Option<f64>; 8]], col: usize) -> (i16, f64) {
    let Some(values) = column(table, raw, col) else {
        return (0, f64::INFINITY);
    };
    if values.is_empty() {
        return (0, 0.0);
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let offset = (-mean / 60.0).round();
    let sse = values
        .iter()
        .map(|v| (v + offset * 60.0).powi(2))
        .sum::<f64>();
    (offset as i16, sse)
}

/// The largest Fajr or Isha offset searched, in minutes (`--max-offset=N`,
/// default 30).
fn max_offset() -> i16 {
    std::env::args()
        .find_map(|a| a.strip_prefix("--max-offset=")?.parse().ok())
        .unwrap_or(30)
}

/// Like [`best_offset`] for a column whose angle is also fitted: the sum
/// of squares includes [`OFFSET_PENALTY`] per day and squared minute.
fn penalised_offset(table: &Table, raw: &[[Option<f64>; 8]], col: usize) -> (i16, f64) {
    let Some(values) = column(table, raw, col) else {
        return (0, f64::INFINITY);
    };
    if values.is_empty() {
        return (0, 0.0);
    }
    let n = values.len() as f64;
    let limit = max_offset();
    (-limit..=limit)
        .map(|k| {
            let shift = f64::from(k) * 60.0;
            let sse = values.iter().map(|v| (v + shift).powi(2)).sum::<f64>();
            (k, sse + n * OFFSET_PENALTY * f64::from(k).powi(2))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((0, f64::INFINITY))
}

fn angles(lo: f64, hi: f64) -> impl Iterator<Item = f64> {
    let (lo, hi) = ((lo * 10.0).round() as i32, (hi * 10.0).round() as i32);
    (lo..=hi).map(|t| f64::from(t) / 10.0)
}

/// The fixed Maghrib-to-Isha gap in minutes outside and inside Ramadan, when
/// the timetable shows one on every day.
fn fixed_gap(table: &Table) -> Option<(u16, Option<u16>)> {
    let gap = |ramadan: bool| -> Option<Option<i64>> {
        let mut gaps = table
            .days
            .iter()
            .filter(|d| d.ramadan == ramadan)
            .filter_map(|d| Some((d.published[ISHA]? - d.published[MAGHRIB]?) / 60));
        let first = match gaps.next() {
            Some(g) => g,
            None => return Some(None),
        };
        gaps.all(|g| g == first).then_some(Some(first))
    };
    let normal = gap(false)??;
    let ramadan = gap(true)?;
    Some((
        u16::try_from(normal).ok()?,
        ramadan
            .filter(|&r| r != normal)
            .and_then(|r| u16::try_from(r).ok()),
    ))
}

fn fit(table: &Table, start: MethodParams, keep_angles: bool, maghrib_angle: bool) -> MethodParams {
    let mut best = start;
    best.adjustments = Adjustments::ZERO;
    if !keep_angles {
        if let Some((minutes, ramadan_minutes)) = fixed_gap(table) {
            best.isha = IshaRule::Interval {
                minutes,
                ramadan_minutes,
            };
        }
        let interval = matches!(best.isha, IshaRule::Interval { .. });
        // Pass 1: per high-latitude rule, the best Fajr angle and the best
        // Isha angle, each judged on its own column.
        let mut best_total = f64::INFINITY;
        for rule in RULES {
            let (mut fajr, mut isha) = ((f64::INFINITY, 0.0), (f64::INFINITY, 0.0));
            for a in angles(10.0, 22.0) {
                let mut m = best;
                m.high_latitude = rule;
                m.fajr_angle = a;
                if !interval {
                    m.isha = IshaRule::Angle(a);
                }
                let raw = raw_residuals(table, &m);
                let f = penalised_offset(table, &raw, FAJR).1;
                let i = penalised_offset(table, &raw, ISHA).1;
                if f < fajr.0 {
                    fajr = (f, a);
                }
                if i < isha.0 {
                    isha = (i, a);
                }
            }
            // Ties keep the earlier rule (Automatic first).
            if fajr.0 + isha.0 < best_total - 1.0 {
                best_total = fajr.0 + isha.0;
                best.high_latitude = rule;
                best.fajr_angle = fajr.1;
                if !interval {
                    best.isha = IshaRule::Angle(isha.1);
                }
            }
        }
        // Pass 2: each angle again with the other one fixed.
        let mut fajr_best = f64::INFINITY;
        let fixed = best;
        for a in angles(10.0, 22.0) {
            let mut m = fixed;
            m.fajr_angle = a;
            let sse = penalised_offset(table, &raw_residuals(table, &m), FAJR).1;
            if sse < fajr_best {
                fajr_best = sse;
                best.fajr_angle = a;
            }
        }
        if !interval {
            let mut isha_best = f64::INFINITY;
            let fixed = best;
            for a in angles(10.0, 22.0) {
                let mut m = fixed;
                m.isha = IshaRule::Angle(a);
                let sse = penalised_offset(table, &raw_residuals(table, &m), ISHA).1;
                if sse < isha_best {
                    isha_best = sse;
                    best.isha = m.isha;
                }
            }
        }
    }
    if keep_angles {
        // Angles stay; only the high-latitude rule is chosen.
        let mut best_total = f64::INFINITY;
        let fixed = best;
        for rule in RULES {
            let mut m = fixed;
            m.high_latitude = rule;
            let raw = raw_residuals(table, &m);
            let total = best_offset(table, &raw, FAJR).1 + best_offset(table, &raw, ISHA).1;
            if total < best_total - 1.0 {
                best_total = total;
                best.high_latitude = rule;
            }
        }
    }
    if maghrib_angle {
        let mut sse_best = best_offset(table, &raw_residuals(table, &best), MAGHRIB).1;
        let fixed = best;
        for a in angles(0.5, 6.0) {
            let mut m = fixed;
            m.maghrib = MaghribRule::Angle(a);
            let (k, sse) = best_offset(table, &raw_residuals(table, &m), MAGHRIB);
            if k == 0 && sse < sse_best {
                sse_best = sse;
                best.maghrib = m.maghrib;
            }
        }
    }
    let raw = raw_residuals(table, &best);
    let (fajr, isha) = if keep_angles {
        (
            best_offset(table, &raw, FAJR).0,
            best_offset(table, &raw, ISHA).0,
        )
    } else {
        (
            penalised_offset(table, &raw, FAJR).0,
            penalised_offset(table, &raw, ISHA).0,
        )
    };
    let other = |col: usize| best_offset(table, &raw, col).0;
    best.adjustments = Adjustments::new(
        fajr,
        other(SUNRISE),
        other(DHUHR),
        other(ASR),
        other(MAGHRIB),
        isha,
    );
    best
}

/// Writes the golden residuals of `method` on `table`.
fn golden(table: &Table, method: Method) -> Result<(), String> {
    let mut params = Params::new(method).allow_unverified();
    params.madhab = table.madhab;
    params.rounding = Rounding::None;
    let mut days = Vec::new();
    for day in &table.days {
        params.ramadan = day.ramadan;
        let times = PrayerTimes::compute(day.date, &table.coords, &table.zone, &params)
            .map_err(|e| format!("{e:?}"))?;
        let mut row = serde_json::Map::new();
        row.insert("date".into(), Value::String(day.date.to_string()));
        for (i, (key, prayer)) in COLUMNS.iter().enumerate() {
            if let (Some(p), Some(c)) = (day.published[i], times.get(*prayer)) {
                row.insert((*key).into(), Value::from(c.timestamp().as_second() - p));
            }
        }
        days.push(Value::Object(row));
    }
    let doc = serde_json::json!({
        "id": table.id,
        "note": "rs-salah (unrounded) minus published, seconds; written by examples/fit_official.rs golden",
        "days": days,
    });
    let dir = std::path::Path::new("tests/data/official/residuals");
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let text = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())? + "\n";
    std::fs::write(dir.join(format!("{}.json", table.id)), text).map_err(|e| e.to_string())?;
    println!("{}: {} days", table.id, table.days.len());
    Ok(())
}

fn report(table: &Table, m: &MethodParams, mode: &str, per_day: bool) {
    let raw = raw_residuals(table, m);
    let a = &m.adjustments;
    let offsets = [a.fajr, a.sunrise, a.dhuhr, a.asr, a.maghrib, a.isha, 0, 0];
    println!(
        "== {} ({mode}): fajr {:.1}, isha {:?}, maghrib {:?}, high-latitude {:?}, offsets {:?}",
        table.id,
        m.fajr_angle,
        m.isha,
        m.maghrib,
        m.high_latitude,
        &offsets[..6]
    );
    if per_day {
        for (day, r) in table.days.iter().zip(&raw) {
            let cells: Vec<String> = r
                .iter()
                .zip(offsets)
                .map(|(v, k)| match v {
                    Some(v) => format!("{:6.0}", v + f64::from(k) * 60.0),
                    None => "     -".to_string(),
                })
                .collect();
            println!("   {} {}", day.date, cells.join(" "));
        }
    }
    let mut tolerance = Vec::new();
    for (i, (key, _)) in COLUMNS.iter().enumerate() {
        let published = table
            .days
            .iter()
            .filter(|d| d.published[i].is_some())
            .count();
        let tested = i < 6 || i == 7;
        if published == 0 {
            if tested {
                tolerance.push("60".to_string());
            }
            continue;
        }
        let mut abs: Vec<f64> = raw
            .iter()
            .filter_map(|r| r[i])
            .map(|v| (v + f64::from(offsets[i]) * 60.0).abs())
            .collect();
        let missing = published - abs.len();
        abs.sort_by(f64::total_cmp);
        let max = abs.last().copied().unwrap_or(f64::NAN);
        let median = abs.get(abs.len() / 2).copied().unwrap_or(f64::NAN);
        println!(
            "   {key:8} n={:3} max {:6.0} s  median {:5.0} s{}",
            abs.len(),
            max,
            median,
            if missing > 0 {
                format!("  ({missing} not computed)")
            } else {
                String::new()
            }
        );
        if tested {
            tolerance.push(format!("{}", (max.ceil() as i64 + 30).max(60)));
        }
    }
    println!(
        "   tolerance: (\"{}\", [{}]),",
        table.id,
        tolerance.join(", ")
    );
    let isha = match m.isha {
        IshaRule::Interval {
            minutes,
            ramadan_minutes,
        } => format!(
            "[{minutes}, {}]",
            ramadan_minutes.map_or("null".into(), |r| r.to_string())
        ),
        IshaRule::Angle(a) => format!("{a:.1}"),
        _ => "null".into(),
    };
    let maghrib = match m.maghrib {
        MaghribRule::Angle(a) => format!("[\"angle\", {a:.1}]"),
        MaghribRule::Interval(n) => format!("[\"min\", {n}]"),
        _ => "null".into(),
    };
    println!(
        "   values: {{\"{}\": [{:.1}, {isha}, {maghrib}, {:?}, \"{:?}\"]}}",
        table.id,
        m.fajr_angle,
        &offsets[..6],
        m.high_latitude
    );
}
