#![allow(clippy::unwrap_used)]
use jiff::ZonedDateTime;
use jiff::civil::{Date, date};
use jiff::tz::TimeZone;
use rs_salah::{
    Coordinates, HighLatitudeRule, Madhab, Method, Params, PolarRule, Prayer, PrayerTimes, Reason,
    Rounding, Shafaq, TimeStatus,
};
use serde::Deserialize;

const ALL: [Prayer; 9] = [
    Prayer::Fajr,
    Prayer::Sunrise,
    Prayer::Dhuhr,
    Prayer::Asr,
    Prayer::Sunset,
    Prayer::Maghrib,
    Prayer::Isha,
    Prayer::Midnight,
    Prayer::LastThird,
];

fn tz(name: &str) -> TimeZone {
    TimeZone::get(name).unwrap()
}

fn times(d: Date, lat: f64, lon: f64, zone: &TimeZone, params: &Params) -> PrayerTimes {
    let coords = Coordinates::new(lat, lon).unwrap();
    PrayerTimes::compute(d, &coords, zone, params).unwrap()
}

fn secs(z: &ZonedDateTime) -> i64 {
    z.timestamp().as_second()
}

fn exact(method: Method) -> Params {
    let mut p = Params::new(method);
    p.rounding = Rounding::None;
    p
}

/// Seconds from Dhuhr to `p`.
fn from_dhuhr(t: &PrayerTimes, p: Prayer) -> i64 {
    secs(t.get(p).unwrap()) - secs(t.get(Prayer::Dhuhr).unwrap())
}

#[test]
fn polar_rules() {
    let zone = tz("Europe/Oslo");
    let places = [
        ("Tromsø", 69.6492, 18.9553),
        ("Longyearbyen", 78.2232, 15.6267),
    ];
    for (name, lat, lon) in places {
        for d in [date(2026, 6, 21), date(2026, 12, 21)] {
            let summer = d.month() == 6;
            // Unavailable: sunrise and sunset carry the reason.
            let t = times(d, lat, lon, &zone, &exact(Method::Mwl));
            let reason = if summer {
                Reason::SunNeverSets
            } else {
                Reason::SunNeverRises
            };
            for p in [Prayer::Sunrise, Prayer::Sunset] {
                assert_eq!(t.status(p), TimeStatus::Unavailable(reason), "{name} {d}");
                assert_eq!(t.get(p), None);
            }

            for rule in [PolarRule::NearestLatitude, PolarRule::ClosestDay] {
                let mut params = exact(Method::Mwl);
                params.polar = rule;
                let t = times(d, lat, lon, &zone, &params);
                // Every time is defined or says why it is not.
                for p in ALL {
                    match (t.get(p), t.status(p)) {
                        (Some(z), _) => {
                            let days = (secs(z) - secs(t.get(Prayer::Dhuhr).unwrap())) / 86_400;
                            assert!(days.abs() <= 1, "{name} {d} {rule:?} {p:?} {z}");
                        }
                        (None, TimeStatus::Unavailable(_)) => {}
                        (None, s) => panic!("{name} {d} {rule:?} {p:?}: {s:?}"),
                    }
                }
                assert_eq!(t.status(Prayer::Dhuhr), TimeStatus::Computed);
                for p in [Prayer::Sunrise, Prayer::Sunset, Prayer::Maghrib] {
                    assert_eq!(t.status(p), TimeStatus::Polar(rule), "{name} {d} {p:?}");
                }
                let [rise, noon, set] = [Prayer::Sunrise, Prayer::Dhuhr, Prayer::Sunset]
                    .map(|p| secs(t.get(p).unwrap()));
                assert!(rise < noon && noon < set, "{name} {d} {rule:?}");
                assert!(
                    t.get(Prayer::Isha).is_some() && t.get(Prayer::Fajr).is_some(),
                    "{name} {d} {rule:?} {:?} {:?}",
                    t.status(Prayer::Fajr),
                    t.status(Prayer::Isha)
                );
            }

            // NearestLatitude: the sunrise is the one at the first latitude,
            // in 0.5° steps toward the equator, where the Sun rises and sets.
            let mut params = exact(Method::Mwl);
            params.polar = PolarRule::NearestLatitude;
            let substituted = times(d, lat, lon, &zone, &params);
            let mut probe = lat;
            let reference = loop {
                probe -= 0.5;
                let t = times(d, probe, lon, &zone, &exact(Method::Mwl));
                if t.get(Prayer::Sunrise).is_some() && t.get(Prayer::Sunset).is_some() {
                    break t;
                }
            };
            for p in [Prayer::Sunrise, Prayer::Sunset] {
                assert_eq!(substituted.get(p), reference.get(p), "{name} {d} {p:?}");
            }

            // ClosestDay: the nearest date, within ±183 days, on which the Sun
            // rises and sets, at the same distance from Dhuhr.
            let mut params = exact(Method::Mwl);
            params.polar = PolarRule::ClosestDay;
            let substituted = times(d, lat, lon, &zone, &params);
            let reference = (1..=183)
                .flat_map(|k| [-k, k])
                .map(|k: i64| d.checked_add(jiff::Span::new().days(k)).unwrap())
                .map(|other| times(other, lat, lon, &zone, &exact(Method::Mwl)))
                .find(|t| t.get(Prayer::Sunrise).is_some() && t.get(Prayer::Sunset).is_some())
                .unwrap();
            for p in [Prayer::Sunrise, Prayer::Sunset] {
                let a = from_dhuhr(&substituted, p);
                let b = from_dhuhr(&reference, p);
                assert!((a - b).abs() <= 1, "{name} {d} {p:?}: {a} vs {b}");
            }
        }
    }
}

#[test]
fn middle_of_night() {
    let zone = tz("Europe/Oslo");
    let (lat, lon) = (59.9139, 10.7522);
    let d = date(2026, 6, 21);
    let mut params = exact(Method::Mwl);
    params.method.high_latitude = HighLatitudeRule::MiddleOfNight;
    let t = times(d, lat, lon, &zone, &params);
    let next = times(d.tomorrow().unwrap(), lat, lon, &zone, &params);
    let sunset = secs(t.get(Prayer::Sunset).unwrap());
    let sunrise = secs(t.get(Prayer::Sunrise).unwrap());
    let night = secs(next.get(Prayer::Sunrise).unwrap()) - sunset;
    let fajr = secs(t.get(Prayer::Fajr).unwrap());
    let isha = secs(t.get(Prayer::Isha).unwrap());
    assert!((fajr - (sunrise - night / 2)).abs() <= 60, "{fajr}");
    assert!((isha - (sunset + night / 2)).abs() <= 60, "{isha}");
    let adjusted = TimeStatus::Adjusted(HighLatitudeRule::MiddleOfNight);
    assert_eq!(t.status(Prayer::Fajr), adjusted);
    assert_eq!(t.status(Prayer::Isha), adjusted);
}

#[test]
fn automatic_matches_none_when_valid() {
    let zone = tz("Africa/Tunis");
    for method in [Method::Mwl, Method::Isna, Method::Egypt, Method::UmmAlQura] {
        let automatic = exact(method);
        assert_eq!(automatic.method.high_latitude, HighLatitudeRule::Automatic);
        let mut none = automatic;
        none.method.high_latitude = HighLatitudeRule::None;
        for d in [
            date(2026, 1, 15),
            date(2026, 3, 20),
            date(2026, 6, 21),
            date(2026, 12, 21),
        ] {
            let a = times(d, 36.8065, 10.1815, &zone, &automatic);
            let b = times(d, 36.8065, 10.1815, &zone, &none);
            assert_eq!(a, b, "{method:?} {d}");
            for p in ALL {
                assert_eq!(a.status(p), TimeStatus::Computed, "{method:?} {d} {p:?}");
            }
        }
    }
}

/// Automatic replaces an Isha that passes the night's middle (ISNA 15° at
/// 51.5° N in June), and Isha stays before Midnight.
#[test]
fn automatic_fixes_late_isha() {
    let zone = tz("Europe/London");
    let d = date(2026, 6, 10);
    let mut none = exact(Method::Isna);
    none.method.high_latitude = HighLatitudeRule::None;
    let raw = times(d, 51.5074, -0.1278, &zone, &none);
    assert!(raw.get(Prayer::Isha).unwrap() > raw.get(Prayer::Midnight).unwrap());
    let t = times(d, 51.5074, -0.1278, &zone, &exact(Method::Isna));
    assert_eq!(
        t.status(Prayer::Isha),
        TimeStatus::Adjusted(HighLatitudeRule::SeventhOfNight)
    );
    assert!(t.get(Prayer::Isha).unwrap() < t.get(Prayer::Midnight).unwrap());
}

#[derive(Deserialize)]
struct Reference {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    city: String,
    latitude: f64,
    longitude: f64,
    tz: String,
    date: String,
    shafaq: String,
    madhab: String,
    fajr: String,
    sunrise: String,
    dhuhr: String,
    asr: String,
    maghrib: String,
    isha: String,
}

fn minutes(hhmm: &str) -> i64 {
    let (h, m) = hhmm.split_once(':').unwrap();
    h.parse::<i64>().unwrap() * 60 + m.parse::<i64>().unwrap()
}

#[test]
fn moonsighting_reference() {
    let data: Reference = serde_json::from_str(include_str!("data/moonsighting.json")).unwrap();
    assert_eq!(data.cases.len(), 18);
    for c in &data.cases {
        let mut params = Params::new(Method::MoonsightingCommittee);
        params.shafaq = match c.shafaq.as_str() {
            "general" => Shafaq::General,
            "ahmer" => Shafaq::Ahmer,
            "abyad" => Shafaq::Abyad,
            other => panic!("{other}"),
        };
        params.madhab = match c.madhab.as_str() {
            "hanafi" => Madhab::Hanafi,
            _ => Madhab::Shafi,
        };
        let d: Date = c.date.parse().unwrap();
        let t = times(d, c.latitude, c.longitude, &tz(&c.tz), &params);
        for (p, expected) in [
            (Prayer::Fajr, &c.fajr),
            (Prayer::Sunrise, &c.sunrise),
            (Prayer::Dhuhr, &c.dhuhr),
            (Prayer::Asr, &c.asr),
            (Prayer::Maghrib, &c.maghrib),
            (Prayer::Isha, &c.isha),
        ] {
            let z = t.get(p).unwrap();
            let got = i64::from(z.hour()) * 60 + i64::from(z.minute());
            assert!(
                (got - minutes(expected)).abs() <= 2,
                "{} {} {} {p:?}: {z} vs {expected}",
                c.city,
                c.date,
                c.shafaq
            );
        }
    }
}

/// Above 55° the committee uses the later (Fajr) or earlier (Isha) of its
/// function and the seventh of the night; above 60°, a day longer than
/// 18 h slides to the seventh of the night at 60°.
#[test]
fn moonsighting_high_latitudes() {
    let zone = tz("Europe/Oslo");
    let params = exact(Method::MoonsightingCommittee);
    let seventh = TimeStatus::Adjusted(HighLatitudeRule::SeventhOfNight);
    // Oslo, 59.9° N, at the June solstice: the seventh is the bound.
    let d = date(2026, 6, 21);
    let t = times(d, 59.9139, 10.7522, &zone, &params);
    let next = times(d.tomorrow().unwrap(), 59.9139, 10.7522, &zone, &params);
    let sunset = secs(t.get(Prayer::Sunset).unwrap());
    let night = secs(next.get(Prayer::Sunrise).unwrap()) - sunset;
    assert_eq!(t.status(Prayer::Isha), seventh);
    assert!((secs(t.get(Prayer::Isha).unwrap()) - (sunset + night / 7)).abs() <= 60);
    assert_eq!(t.status(Prayer::Fajr), seventh);

    // Tromsø, 69.6° N, on 2026-05-10: the Sun sets but the day is over 18 h,
    // so Fajr and Isha are those of 60° N on the same meridian.
    let d = date(2026, 5, 10);
    let lon = 18.9553;
    let t = times(d, 69.6492, lon, &zone, &params);
    let at60 = times(d, 60.0, lon, &zone, &params);
    let day = secs(t.get(Prayer::Sunset).unwrap()) - secs(t.get(Prayer::Sunrise).unwrap());
    assert!(day > 18 * 3600);
    for p in [Prayer::Fajr, Prayer::Isha] {
        assert_eq!(t.status(p), seventh, "{p:?}");
        assert_eq!(t.get(p), at60.get(p), "{p:?}");
    }
    let [isha, midnight] = [Prayer::Isha, Prayer::Midnight].map(|p| secs(t.get(p).unwrap()));
    assert!(isha < midnight);
}
