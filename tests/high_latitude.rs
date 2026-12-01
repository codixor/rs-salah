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
    let mut p = Params::new(method).allow_unverified();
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

/// The local `YYYY-MM-DDTHH:MM` time in `zone`, as a zoned time.
fn local(text: &str, zone: &TimeZone) -> ZonedDateTime {
    let civil: jiff::civil::DateTime = text.parse().unwrap();
    zone.to_zoned_datetime(civil).unwrap()
}

#[test]
fn moonsighting_reference() {
    let data: Reference = serde_json::from_str(include_str!("data/moonsighting.json")).unwrap();
    assert_eq!(data.cases.len(), 24);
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
        let zone = tz(&c.tz);
        let t = times(d, c.latitude, c.longitude, &zone, &params);
        for (p, expected) in [
            (Prayer::Fajr, &c.fajr),
            (Prayer::Sunrise, &c.sunrise),
            (Prayer::Dhuhr, &c.dhuhr),
            (Prayer::Asr, &c.asr),
            (Prayer::Maghrib, &c.maghrib),
            (Prayer::Isha, &c.isha),
        ] {
            // Date and time: within 2 min of the published local time.
            let z = t.get(p).unwrap();
            assert!(
                (secs(z) - secs(&local(expected, &zone))).abs() <= 120,
                "{} {} {} {p:?}: {z} vs {expected}",
                c.city,
                c.date,
                c.shafaq
            );
        }
    }
}

/// Above 55° the committee uses the later (Fajr) or earlier (Isha) of its
/// function and the seventh of the night, at the true latitude in every
/// season (its timetables for 64° N show no slide to 60°).
#[test]
fn moonsighting_high_latitudes() {
    let params = exact(Method::MoonsightingCommittee);
    let seventh = TimeStatus::Adjusted(HighLatitudeRule::SeventhOfNight);
    let night_around = |zone: &TimeZone, lat: f64, lon: f64, d: Date| {
        let yesterday = times(d.yesterday().unwrap(), lat, lon, zone, &params);
        let t = times(d, lat, lon, zone, &params);
        let tomorrow = times(d.tomorrow().unwrap(), lat, lon, zone, &params);
        let s = |t: &PrayerTimes, p| secs(t.get(p).unwrap());
        let past = s(&t, Prayer::Sunrise) - s(&yesterday, Prayer::Sunset);
        let coming = s(&tomorrow, Prayer::Sunrise) - s(&t, Prayer::Sunset);
        (t, past, coming)
    };
    let s = |t: &PrayerTimes, p| secs(t.get(p).unwrap());

    // Oslo, 59.9° N, and Reykjavik, 64.1° N, near the June solstice (day
    // 18.8 h and 21 h): the sevenths are the bounds.
    for (zone, lat, lon) in [
        ("Europe/Oslo", 59.9139, 10.7522),
        ("Atlantic/Reykjavik", 64.1466, -21.9426),
    ] {
        let zone = tz(zone);
        let (t, past, coming) = night_around(&zone, lat, lon, date(2026, 6, 21));
        assert_eq!(t.status(Prayer::Fajr), seventh);
        assert_eq!(t.status(Prayer::Isha), seventh);
        assert!((s(&t, Prayer::Fajr) - (s(&t, Prayer::Sunrise) - past / 7)).abs() <= 1);
        assert!((s(&t, Prayer::Isha) - (s(&t, Prayer::Sunset) + coming / 7)).abs() <= 1);
        assert!(s(&t, Prayer::Isha) < s(&t, Prayer::Midnight));
    }

    // Reykjavik on 2026-12-21, a day under 6 h: the function is later than
    // the last seventh for Fajr and earlier than the first seventh for
    // Isha, so both are the function: 75 + k/55 * 64.1466 minutes.
    let zone = tz("Atlantic/Reykjavik");
    let (lat, lon) = (64.1466, -21.9426);
    let (t, past, coming) = night_around(&zone, lat, lon, date(2026, 12, 21));
    let day = s(&t, Prayer::Sunset) - s(&t, Prayer::Sunrise);
    assert!(day < 6 * 3600);
    assert_eq!(t.status(Prayer::Fajr), TimeStatus::Computed);
    assert_eq!(t.status(Prayer::Isha), TimeStatus::Computed);
    let fajr_minutes = 75.0 + 28.65 / 55.0 * lat;
    let isha_minutes = 75.0 + 25.6 / 55.0 * lat;
    let fajr = s(&t, Prayer::Sunrise) - s(&t, Prayer::Fajr);
    let isha = s(&t, Prayer::Isha) - s(&t, Prayer::Sunset);
    assert!((fajr as f64 - fajr_minutes * 60.0).abs() <= 1.0, "{fajr}");
    assert!((isha as f64 - isha_minutes * 60.0).abs() <= 1.0, "{isha}");
    assert!(fajr < past / 7 && isha < coming / 7);
}

/// Automatic keeps Isha before Midnight as shown, after the Isha minute
/// adjustment (UOIF adds 5 min; found by `order_invariant`).
#[test]
fn automatic_isha_adjusted_before_midnight() {
    let d = date(1905, 12, 1);
    let zone = TimeZone::UTC;
    let mut params = exact(Method::Uoif);
    assert_eq!(params.method.high_latitude, HighLatitudeRule::Automatic);
    for extra in [0, 5, 30] {
        params.extra.isha = extra;
        let t = times(d, -54.342_195_699, 0.0, &zone, &params);
        let isha = secs(t.get(Prayer::Isha).unwrap());
        let midnight = secs(t.get(Prayer::Midnight).unwrap());
        assert!(
            isha < midnight,
            "extra {extra}: isha {isha} midnight {midnight}"
        );
    }
}

/// `Automatic` bounds Fajr and Isha every day (the middle of the night up to
/// 43°, one seventh from 48°, blended between), so neither jumps between
/// consecutive days.
/// Before 0.1.0 it applied no correction until the raw time failed: London
/// MWL Fajr went 01:18 -> 03:49 on 22-23 May and Isha 23:23 -> 21:56 on
/// 13-14 May 2026.
#[test]
fn automatic_is_continuous_through_the_year() {
    let cities = [
        ("Milan", 45.4642, 9.19, "Europe/Rome"),
        ("Zurich", 47.3769, 8.5417, "Europe/Zurich"),
        ("Paris", 48.8566, 2.3522, "Europe/Paris"),
        ("London", 51.5074, -0.1278, "Europe/London"),
        ("Berlin", 52.52, 13.405, "Europe/Berlin"),
        ("Moscow", 55.7558, 37.6173, "Europe/Moscow"),
        ("Oslo", 59.9139, 10.7522, "Europe/Oslo"),
        ("Reykjavik", 64.1466, -21.9426, "Atlantic/Reykjavik"),
    ];
    let mut worst = 0;
    for (name, lat, lon, zone) in cities {
        let zone = tz(zone);
        for method in [Method::Mwl, Method::Isna, Method::Egypt] {
            let params = exact(method);
            assert_eq!(params.method.high_latitude, HighLatitudeRule::Automatic);
            let days: Vec<(Date, PrayerTimes)> = (0..366)
                .map(|i| {
                    let d = date(2026, 1, 1)
                        .checked_add(jiff::Span::new().days(i))
                        .unwrap();
                    (d, times(d, lat, lon, &zone, &params))
                })
                .collect();
            for prayer in [Prayer::Fajr, Prayer::Isha] {
                for w in days.windows(2) {
                    let ((_, a), (d, b)) = (&w[0], &w[1]);
                    let (ta, tb) = (secs(a.get(prayer).unwrap()), secs(b.get(prayer).unwrap()));
                    let step = (tb - ta - 86_400).abs();
                    worst = worst.max(step);
                    // A raw time speeds up on its last days before it
                    // fails (Zurich, Egypt 19.5°, Fajr: 6.5 min then
                    // 12 min to the middle of the night); the old jump was
                    // up to 151 min.
                    assert!(
                        step <= 900,
                        "{name} {method:?} {prayer:?} {d}: moved {step} s"
                    );
                }
            }
        }
    }
    println!("largest day-to-day step: {worst} s");
}

/// A high-latitude rule never puts Isha before Maghrib as shown. Maghrib-angle
/// methods (tehran 4.5°, jafari 4°) at Oslo in June: the first seventh of a
/// short night ends before the Sun is 4.5° down.
#[test]
fn isha_never_before_maghrib() {
    let zone = tz("Europe/Oslo");
    let d = date(2026, 6, 1);
    let rules = [
        HighLatitudeRule::Automatic,
        HighLatitudeRule::SeventhOfNight,
        HighLatitudeRule::TwilightAngle,
        HighLatitudeRule::MiddleOfNight,
    ];
    let mut clamped = 0;
    for method in [Method::Tehran, Method::Jafari] {
        for rule in rules {
            let mut params = exact(method);
            params.method.high_latitude = rule;
            let t = times(d, 59.9139, 10.7522, &zone, &params);
            let maghrib = secs(t.get(Prayer::Maghrib).unwrap());
            let isha = secs(t.get(Prayer::Isha).unwrap());
            assert!(isha >= maghrib, "{method:?} {rule:?}: {isha} < {maghrib}");
            if isha == maghrib {
                clamped += 1;
                assert!(matches!(t.status(Prayer::Isha), TimeStatus::Adjusted(_)));
            }
        }
    }
    assert!(clamped > 0, "the case no longer needs the clamp");
    // With minute adjustments: mississauga's Isha −8 min at Tromsø in spring.
    let t = times(
        date(2026, 5, 1),
        69.6492,
        18.9553,
        &zone,
        &exact(Method::Mississauga),
    );
    let maghrib = secs(t.get(Prayer::Maghrib).unwrap());
    let isha = secs(t.get(Prayer::Isha).unwrap());
    assert!(isha >= maghrib, "mississauga: {isha} < {maghrib}");
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(600))]
    /// Isha is never before Maghrib, for every method and high-latitude
    /// rule, up to 70° from the equator.
    #[test]
    fn maghrib_not_after_isha(
        lat in -70.0f64..=70.0,
        lon in -180.0f64..180.0,
        day in 0i32..109_572,
        method in 0usize..Method::ALL.len(),
        rule in 0usize..6,
    ) {
        let d = date(1900, 1, 1).checked_add(jiff::Span::new().days(day)).unwrap();
        let zone = TimeZone::fixed(
            jiff::tz::Offset::from_seconds((lon / 15.0).round() as i32 * 3600).unwrap(),
        );
        let mut params = exact(Method::ALL[method]);
        params.method.high_latitude = [
            HighLatitudeRule::None,
            HighLatitudeRule::MiddleOfNight,
            HighLatitudeRule::SeventhOfNight,
            HighLatitudeRule::TwilightAngle,
            HighLatitudeRule::Automatic,
            HighLatitudeRule::AutomaticUnblended,
        ][rule];
        let t = times(d, lat, lon, &zone, &params);
        if let (Some(m), Some(i)) = (t.get(Prayer::Maghrib), t.get(Prayer::Isha)) {
            proptest::prop_assert!(secs(m) <= secs(i), "{} {} {:?}", secs(m), secs(i), t.status(Prayer::Isha));
        }
    }
}

#[test]
fn polar_night_divisions_use_the_next_schedule() {
    use rs_salah::MidnightMode;
    let zone = tz("Europe/Oslo");
    for d in [date(2026, 6, 21), date(2026, 7, 20), date(2026, 7, 24)] {
        for rule in [PolarRule::ClosestDay, PolarRule::NearestLatitude] {
            for mode in [MidnightMode::SunsetToFajr, MidnightMode::SunsetToSunrise] {
                let mut params = exact(Method::Mwl);
                params.polar = rule;
                params.method.midnight = mode;
                params.extra.fajr = 3;
                params.extra.sunrise = 4;
                let t = times(d, 69.6492, 18.9553, &zone, &params);
                let next = times(d.tomorrow().unwrap(), 69.6492, 18.9553, &zone, &params);
                let end = if mode == MidnightMode::SunsetToFajr {
                    Prayer::Fajr
                } else {
                    Prayer::Sunrise
                };
                let start = secs(t.get(Prayer::Sunset).unwrap());
                let night = secs(next.get(end).unwrap()) - start;
                assert!(night > 0);
                for (event, fraction) in [
                    (Prayer::Midnight, night / 2),
                    (Prayer::LastThird, night * 2 / 3),
                ] {
                    let actual = secs(t.get(event).unwrap());
                    assert!(
                        (actual - start - fraction).abs() <= 1,
                        "{d} {rule:?} {mode:?} {event:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn twilight_angle_rejects_portions_larger_than_the_night() {
    use rs_salah::{Error, IshaRule};
    let london = Coordinates::new(51.5074, -0.1278).unwrap();
    let zone = tz("Europe/London");
    let compute = |p: &Params| PrayerTimes::compute(date(2026, 6, 21), &london, &zone, p);
    let mut params = exact(Method::Mwl);
    params.method.high_latitude = HighLatitudeRule::TwilightAngle;
    for (fajr, isha) in [(75.0, 18.0), (18.0, 75.0)] {
        params.method.fajr_angle = fajr;
        params.method.isha = IshaRule::Angle(isha);
        assert!(matches!(compute(&params), Err(Error::InvalidParams(_))));
    }
    params.method.fajr_angle = 60.0;
    params.method.isha = IshaRule::Angle(60.0);
    assert!(compute(&params).is_ok());
    params.method.high_latitude = HighLatitudeRule::None;
    params.method.fajr_angle = 75.0;
    assert!(compute(&params).is_ok());
}

/// `Automatic` has no cliff in latitude. Before, it switched from the middle
/// of the night to one seventh at exactly 48°: on 21 June 2026 (MWL) Fajr
/// was 00:58 at 47.99° and 03:08 at 48.00°.
#[test]
fn automatic_is_continuous_across_latitude() {
    let zone = TimeZone::fixed(jiff::tz::offset(1));
    let params = exact(Method::Mwl);
    assert_eq!(params.method.high_latitude, HighLatitudeRule::Automatic);
    for d in [date(2026, 3, 20), date(2026, 6, 21), date(2026, 12, 21)] {
        for south in [false, true] {
            // 40.00° to 55.00° in steps of 0.01° (about 1.1 km).
            let at = |i: i32| {
                let lat = f64::from(4000 + i) / 100.0;
                times(d, if south { -lat } else { lat }, 11.0, &zone, &params)
            };
            let mut before = at(0);
            for i in 1..=1500 {
                let here = at(i);
                for prayer in [Prayer::Fajr, Prayer::Isha] {
                    let (a, b) = (
                        secs(before.get(prayer).unwrap()),
                        secs(here.get(prayer).unwrap()),
                    );
                    assert!(
                        (a - b).abs() <= 120,
                        "{d} south {south} {prayer:?} at step {i}: moved {} s",
                        (a - b).abs()
                    );
                }
                before = here;
            }
        }
    }
}

/// What a time replaced by `Automatic` reports: the fixed rule it equals up
/// to 43° and from 48°, and `Automatic` itself in the blended band.
#[test]
fn automatic_reports_its_rule() {
    let zone = TimeZone::fixed(jiff::tz::offset(1));
    let params = exact(Method::Mwl);
    let d = date(2026, 6, 21);
    for (lat, rule) in [
        (47.0, HighLatitudeRule::Automatic),
        (48.0, HighLatitudeRule::SeventhOfNight),
        (51.5, HighLatitudeRule::SeventhOfNight),
    ] {
        let t = times(d, lat, 11.0, &zone, &params);
        assert_eq!(
            t.status(Prayer::Fajr),
            TimeStatus::Adjusted(rule),
            "latitude {lat}"
        );
    }
    // At 48° the blend meets the seventh exactly.
    let mut seventh = params;
    seventh.method.high_latitude = HighLatitudeRule::SeventhOfNight;
    assert_eq!(
        times(d, 48.0, 11.0, &zone, &params).get(Prayer::Fajr),
        times(d, 48.0, 11.0, &zone, &seventh).get(Prayer::Fajr)
    );
}

#[test]
fn automatic_applies_the_expected_night_fraction() {
    use rs_salah::IshaRule;
    let d = date(2026, 6, 21);
    let zone = TimeZone::UTC;
    let mut params = exact(Method::Mwl);
    // Neither angle is reachable at these latitudes on the summer solstice.
    params.method.fajr_angle = 25.0;
    params.method.isha = IshaRule::Angle(25.0);
    for (lat, fraction, rule) in [
        (43.0, 0.5, HighLatitudeRule::MiddleOfNight),
        (45.5, 9.0 / 28.0, HighLatitudeRule::Automatic),
        (48.0, 1.0 / 7.0, HighLatitudeRule::SeventhOfNight),
    ] {
        let today = times(d, lat, 11.0, &zone, &params);
        let before = times(d.yesterday().unwrap(), lat, 11.0, &zone, &params);
        let after = times(d.tomorrow().unwrap(), lat, 11.0, &zone, &params);
        let at = |t: &PrayerTimes, p| secs(t.get(p).unwrap()) as f64;
        let sunrise = at(&today, Prayer::Sunrise);
        let sunset = at(&today, Prayer::Sunset);
        let fajr = sunrise - fraction * (sunrise - at(&before, Prayer::Sunset));
        let isha = sunset + fraction * (at(&after, Prayer::Sunrise) - sunset);
        for (prayer, expected) in [
            (Prayer::Fajr, fajr),
            (Prayer::Isha, isha.min(at(&today, Prayer::Midnight))),
        ] {
            assert_eq!(
                today.status(prayer),
                TimeStatus::Adjusted(rule),
                "{lat} {prayer:?}"
            );
            // Public timestamps are rounded to the nearest second.
            assert!(
                (at(&today, prayer) - expected).abs() <= 1.0,
                "{lat} {prayer:?}"
            );
        }
    }
}

#[test]
fn fribourg_keeps_the_published_copenhagen_summer_schedule() {
    use jiff::civil::time;
    let params = Params::new(Method::Fribourg).allow_unverified();
    let t = times(
        date(2026, 6, 21),
        55.6761,
        12.5683,
        &tz("Europe/Copenhagen"),
        &params,
    );
    for (prayer, expected) in [
        (Prayer::Fajr, time(3, 30, 0, 0)),
        (Prayer::Isha, time(23, 12, 0, 0)),
        (Prayer::Midnight, time(0, 44, 0, 0)),
    ] {
        assert_eq!(
            t.get(prayer).map(ZonedDateTime::time),
            Some(expected),
            "{prayer:?}"
        );
    }
}

#[test]
fn moving_the_next_fajr_can_move_midnight_and_isha_later() {
    use jiff::civil::time;
    use rs_salah::{IshaRule, MethodParams};
    let zone = TimeZone::fixed(jiff::tz::offset(1));
    let mut params = Params::custom(MethodParams::new(25.0, IshaRule::Angle(25.0)));
    for (rule, expected) in [
        (HighLatitudeRule::AutomaticUnblended, time(22, 12, 0, 0)),
        (HighLatitudeRule::Automatic, time(22, 48, 0, 0)),
    ] {
        params.method.high_latitude = rule;
        let t = times(date(2026, 6, 21), 45.0, 11.0, &zone, &params);
        assert_eq!(t.get(Prayer::Isha).unwrap().time(), expected);
        assert_eq!(t.get(Prayer::Isha), t.get(Prayer::Midnight));
    }
}
