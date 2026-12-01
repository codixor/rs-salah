#![allow(clippy::unwrap_used)]
use jiff::ZonedDateTime as Zoned;
use jiff::civil::{Date, date};
use jiff::tz::{Offset, TimeZone};
use proptest::prelude::*;
use rs_salah::{
    Coordinates, Error, HighLatitudeRule, Madhab, Method, MidnightMode, Params, Prayer,
    PrayerTimes, Reason, Rounding, TimeStatus,
};

fn tz(name: &str) -> TimeZone {
    TimeZone::get(name).unwrap()
}

fn times(d: Date, lat: f64, lon: f64, zone: &TimeZone, params: &Params) -> PrayerTimes {
    let coords = Coordinates::new(lat, lon).unwrap();
    PrayerTimes::compute(d, &coords, zone, params).unwrap()
}

fn secs(z: &Zoned) -> i64 {
    z.timestamp().as_second()
}

/// Minutes after local midnight of the wall-clock time.
fn wall_minutes(z: &Zoned) -> i64 {
    i64::from(z.hour()) * 60 + i64::from(z.minute())
}

const ORDER: [Prayer; 8] = [
    Prayer::Fajr,
    Prayer::Sunrise,
    Prayer::Dhuhr,
    Prayer::Asr,
    Prayer::Sunset,
    Prayer::Maghrib,
    Prayer::Isha,
    Prayer::Midnight,
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]
    #[test]
    fn order_invariant(
        lat in -70.0f64..=70.0,
        lon in -180.0f64..180.0,
        // 1900-01-01 ..= 2200-12-30, so the next day is supported too.
        day in 0i32..109_572,
        method in 0usize..Method::ALL.len(),
        hanafi in any::<bool>(),
    ) {
        let d = date(1900, 1, 1).checked_add(jiff::Span::new().days(day)).unwrap();
        let zone = TimeZone::fixed(Offset::from_seconds((lon / 15.0).round() as i32 * 3600).unwrap());
        let mut params = Params::new(Method::ALL[method]).allow_unverified();
        params.rounding = Rounding::None;
        if hanafi { params.madhab = Madhab::Hanafi; }
        // Automatic bounds Isha at every latitude. Other rules can legitimately
        // place it after Midnight (for example, a fixed interval in a short night).
        let high = lat.abs() > 55.0;
        let t = times(d, lat, lon, &zone, &params);
        let automatic = matches!(params.method.high_latitude, HighLatitudeRule::Automatic | HighLatitudeRule::AutomaticUnblended);
        if automatic {
            if let (Some(isha), Some(midnight)) = (t.get(Prayer::Isha), t.get(Prayer::Midnight)) {
                prop_assert!(isha <= midnight);
            }
        }
        let all: Option<Vec<i64>> = ORDER.iter().map(|&p| t.get(p).map(secs)).collect();
        if let Some(v) = all {
            for (i, w) in v.windows(2).enumerate() {
                if high && ORDER[i] == Prayer::Isha && !automatic {
                    continue;
                }
                // With no high-latitude rule (czech, luxembourg, munchen,
                // whose timetables apply none) Isha may pass Midnight far
                // from the authority's own latitude; MiddleOfNight
                // (eindhoven) bounds Isha by the middle of sunset to sunrise,
                // after Midnight, as `HighLatitudeRule::MiddleOfNight`
                // documents.
                if ORDER[i] == Prayer::Isha
                    && matches!(
                        params.method.high_latitude,
                        HighLatitudeRule::None | HighLatitudeRule::MiddleOfNight
                    )
                {
                    continue;
                }
                // Sunset ≤ Maghrib, Maghrib ≤ Isha (a high-latitude rule can
                // hold Isha at Maghrib) and Isha ≤ Midnight (`Automatic`
                // bounds Isha by Midnight itself).
                if matches!(ORDER[i], Prayer::Sunset | Prayer::Maghrib | Prayer::Isha) {
                    prop_assert!(w[0] <= w[1], "{:?} {:?}", ORDER[i], v);
                } else {
                    prop_assert!(w[0] < w[1], "{:?} {:?}", ORDER[i], v);
                }
            }
            let next = times(d.tomorrow().unwrap(), lat, lon, &zone, &params);
            if let (Some(last), Some(fajr)) = (t.get(Prayer::LastThird), next.get(Prayer::Fajr)) {
                prop_assert!(v[7] < secs(last) && secs(last) < secs(fajr));
            }
        }
    }
}

#[test]
fn hanafi_later() {
    let zone = tz("Africa/Tunis");
    let shafi = Params::new(Method::Mwl);
    let mut hanafi = shafi;
    hanafi.madhab = Madhab::Hanafi;
    for d in [date(2026, 1, 15), date(2026, 6, 21)] {
        let a = times(d, 36.8065, 10.1815, &zone, &shafi);
        let b = times(d, 36.8065, 10.1815, &zone, &hanafi);
        assert!(b.get(Prayer::Asr).unwrap() > a.get(Prayer::Asr).unwrap());
        assert_eq!(a.get(Prayer::Dhuhr), b.get(Prayer::Dhuhr));
    }
}

#[test]
fn umm_al_qura_ramadan() {
    let zone = tz("Asia/Riyadh");
    let mut params = Params::new(Method::UmmAlQura);
    let d = date(2026, 3, 1);
    let gap = |p: &Params| {
        let t = times(d, 21.4225, 39.8262, &zone, p);
        secs(t.get(Prayer::Isha).unwrap()) - secs(t.get(Prayer::Maghrib).unwrap())
    };
    assert_eq!(gap(&params), 90 * 60);
    params.ramadan = true;
    assert_eq!(gap(&params), 120 * 60);
}

#[test]
fn rounding() {
    let zone = tz("Africa/Tunis");
    let mut exact = Params::new(Method::Mwl);
    exact.rounding = Rounding::None;
    let mut nearest = exact;
    nearest.rounding = Rounding::Nearest;
    let mut up = exact;
    up.rounding = Rounding::Up;
    let (mut saw_29, mut saw_30, mut saw_kept) = (false, false, false);
    let mut d = date(2026, 1, 1);
    while d.year() == 2026 {
        let [e, n, u] = [&exact, &nearest, &up].map(|p| times(d, 36.8065, 10.1815, &zone, p));
        for p in ORDER {
            let (e, n, u) = (e.get(p).unwrap(), n.get(p).unwrap(), u.get(p).unwrap());
            let s = i64::from(e.second());
            assert_eq!(e.subsec_nanosecond(), 0);
            saw_kept |= s != 0;
            saw_29 |= s == 29;
            saw_30 |= s == 30;
            let floor = secs(e) - s;
            let ceil = if s == 0 { floor } else { floor + 60 };
            assert_eq!(
                secs(n),
                if s >= 30 { floor + 60 } else { floor },
                "{p:?} {e}"
            );
            assert_eq!(secs(u), ceil, "{p:?} {e}");
            assert_eq!((n.second(), u.second()), (0, 0));
        }
        d = d.tomorrow().unwrap();
    }
    assert!(saw_29 && saw_30 && saw_kept);
}

#[test]
fn dst_days() {
    let mut params = Params::new(Method::Mwl);
    params.rounding = Rounding::None;
    // Dhuhr's wall-clock time jumps by the DST change, and nothing panics.
    for (zone, lat, lon, d, jump) in [
        ("Europe/Paris", 48.8566, 2.3522, date(2027, 3, 28), 60),
        ("Europe/Paris", 48.8566, 2.3522, date(2027, 10, 31), -60),
        ("America/Toronto", 43.6532, -79.3832, date(2027, 3, 14), 60),
        ("America/Toronto", 43.6532, -79.3832, date(2027, 11, 7), -60),
    ] {
        let zone = tz(zone);
        let before = times(d.yesterday().unwrap(), lat, lon, &zone, &params);
        let on = times(d, lat, lon, &zone, &params);
        let shift = wall_minutes(on.get(Prayer::Dhuhr).unwrap())
            - wall_minutes(before.get(Prayer::Dhuhr).unwrap());
        assert!((shift - jump).abs() <= 1, "{d}: {shift}");
        for p in ORDER {
            let z = on.get(p).unwrap();
            assert_eq!(z.offset(), zone.to_offset(z.timestamp()));
            if p != Prayer::Midnight {
                assert_eq!(z.date(), d, "{p:?}");
            }
        }
    }
    // Half- and three-quarter-hour offsets: Dhuhr near 12:00 mean solar time.
    for (zone, lat, lon, offset_min) in [
        ("Asia/Kolkata", 28.6139, 77.209, 330),
        ("Asia/Kathmandu", 27.7172, 85.324, 345),
    ] {
        let zone = tz(zone);
        let t = times(date(2027, 3, 28), lat, lon, &zone, &params);
        let dhuhr = t.get(Prayer::Dhuhr).unwrap();
        assert_eq!(dhuhr.offset().seconds(), offset_min * 60);
        let mean_noon = 720.0 - lon * 4.0 + f64::from(offset_min);
        assert!(
            (wall_minutes(dhuhr) as f64 - mean_noon).abs() < 17.0,
            "{dhuhr}"
        );
    }
}

#[test]
fn isha_after_midnight() {
    let d = date(2026, 6, 21);
    let check = |t: &PrayerTimes| {
        let dhuhr = t.get(Prayer::Dhuhr).unwrap();
        assert_eq!(dhuhr.date(), d);
        match t.get(Prayer::Isha) {
            Some(isha) => {
                assert!(isha > t.get(Prayer::Maghrib).unwrap());
                assert!(isha.date() == d || isha.date() == d.tomorrow().unwrap());
            }
            None => assert!(matches!(t.status(Prayer::Isha), TimeStatus::Unavailable(_))),
        }
    };
    // Uncorrected times (no high-latitude rule).
    let uncorrected = |m: Method| {
        let mut p = Params::new(m).allow_unverified();
        p.method.high_latitude = HighLatitudeRule::None;
        p
    };
    let london = tz("Europe/London");
    let karachi = times(d, 51.5074, -0.1278, &london, &uncorrected(Method::Karachi));
    check(&karachi);
    assert_eq!(
        karachi.status(Prayer::Isha),
        TimeStatus::Unavailable(Reason::SunNeverReachesAngle)
    );
    // The default (Automatic) supplies it from the first seventh of the night.
    let corrected = times(d, 51.5074, -0.1278, &london, &Params::new(Method::Karachi));
    check(&corrected);
    assert_eq!(
        corrected.status(Prayer::Isha),
        TimeStatus::Adjusted(HighLatitudeRule::SeventhOfNight)
    );
    // Paris with ISNA 15°: Isha exists and falls after local midnight.
    let paris = times(
        d,
        48.8566,
        2.3522,
        &tz("Europe/Paris"),
        &uncorrected(Method::Isna),
    );
    check(&paris);
    assert_eq!(paris.get(Prayer::Isha).unwrap().date(), date(2026, 6, 22));
    assert_eq!(paris.status(Prayer::Isha), TimeStatus::Computed);
    // East of UTC, Fajr's UTC instant is on the previous UTC day; west of
    // UTC, Isha's is on the next. Local dates stay on `d`.
    for (zone, lat, lon) in [
        ("Asia/Tokyo", 35.6762, 139.6503),
        ("America/Los_Angeles", 34.0522, -118.2437),
    ] {
        let t = times(d, lat, lon, &tz(zone), &Params::new(Method::Mwl));
        for p in &ORDER[..7] {
            assert_eq!(t.get(*p).unwrap().date(), d, "{zone} {p:?}");
        }
        assert_eq!(t.date(), d);
    }
}

#[test]
fn adjustments() {
    let zone = tz("Africa/Tunis");
    let base = Params::new(Method::Mwl);
    let mut moved = base;
    moved.extra.fajr = 2;
    let d = date(2026, 4, 10);
    let a = times(d, 36.8065, 10.1815, &zone, &base);
    let b = times(d, 36.8065, 10.1815, &zone, &moved);
    assert_eq!(
        secs(b.get(Prayer::Fajr).unwrap()) - secs(a.get(Prayer::Fajr).unwrap()),
        120
    );
    assert_eq!(a.get(Prayer::Sunrise), b.get(Prayer::Sunrise));
}

#[test]
fn supported_date_range() {
    let coords = Coordinates::new(36.8, 10.18).unwrap();
    let zone = tz("Africa/Tunis");
    let params = Params::new(Method::Mwl);
    for d in [date(1900, 1, 1), date(2200, 12, 31)] {
        assert!(
            PrayerTimes::compute(d, &coords, &zone, &params).is_ok(),
            "{d}"
        );
    }
    for d in [date(1899, 12, 31), date(2201, 1, 1)] {
        assert_eq!(
            PrayerTimes::compute(d, &coords, &zone, &params).err(),
            Some(Error::UnsupportedDate)
        );
    }
}

#[test]
fn method_ids_round_trip() {
    for &m in Method::ALL {
        assert_eq!(Method::from_id(m.id()), Some(m));
    }
    assert_eq!(Method::from_id("nope"), None);
    assert_eq!(Params::new(Method::Custom).method, Method::Mwl.params());
}

#[test]
fn polar_statuses_are_reasons() {
    let params = Params::new(Method::Mwl);
    let zone = tz("Europe/Oslo");
    // Longyearbyen: midnight sun in June, polar night in December.
    let summer = times(date(2026, 6, 21), 78.2232, 15.6267, &zone, &params);
    assert_eq!(
        summer.status(Prayer::Sunset),
        TimeStatus::Unavailable(Reason::SunNeverSets)
    );
    assert!(summer.get(Prayer::Dhuhr).is_some());
    let winter = times(date(2026, 12, 21), 78.2232, 15.6267, &zone, &params);
    assert_eq!(
        winter.status(Prayer::Sunrise),
        TimeStatus::Unavailable(Reason::SunNeverRises)
    );
    assert_eq!(winter.get(Prayer::Sunrise), None);
}

/// Midnight and the last third divide the night from sunset to the next Fajr
/// as shown, including Fajr's minute adjustment (london: −30 min).
#[test]
fn midnight_uses_shown_fajr() {
    let zone = tz("Europe/London");
    let d = date(2026, 12, 1);
    for method in [Method::London, Method::Eindhoven, Method::Mwl] {
        let mut params = Params::new(method).allow_unverified();
        params.rounding = Rounding::None;
        for extra in [0, 7] {
            params.extra.fajr = extra;
            let t = times(d, 51.5074, -0.1278, &zone, &params);
            let next = times(d.tomorrow().unwrap(), 51.5074, -0.1278, &zone, &params);
            let sunset = secs(t.get(Prayer::Sunset).unwrap());
            let night = secs(next.get(Prayer::Fajr).unwrap()) - sunset;
            let midnight = secs(t.get(Prayer::Midnight).unwrap());
            let last = secs(t.get(Prayer::LastThird).unwrap());
            assert!(
                (midnight - (sunset + night / 2)).abs() <= 1,
                "{method:?} {extra}"
            );
            assert!(
                (last - (sunset + night * 2 / 3)).abs() <= 1,
                "{method:?} {extra}"
            );
        }
    }
}

/// `MidnightMode::SunsetToSunrise` divides the night from sunset to the next
/// sunrise; `SunsetToFajr` from sunset to the next Fajr.
#[test]
fn midnight_modes() {
    let zone = tz("Asia/Tehran");
    let d = date(2026, 3, 1);
    let (lat, lon) = (35.6892, 51.389);
    let mut params = Params::new(Method::Tehran);
    params.rounding = Rounding::None;
    assert_eq!(params.method.midnight, MidnightMode::SunsetToFajr);
    assert_eq!(Method::Jafari.params().midnight, MidnightMode::SunsetToFajr);
    params.method.midnight = MidnightMode::SunsetToSunrise;
    let t = times(d, lat, lon, &zone, &params);
    let next = times(d.tomorrow().unwrap(), lat, lon, &zone, &params);
    let sunset = secs(t.get(Prayer::Sunset).unwrap());
    let night = secs(next.get(Prayer::Sunrise).unwrap()) - sunset;
    let midnight = secs(t.get(Prayer::Midnight).unwrap());
    let last = secs(t.get(Prayer::LastThird).unwrap());
    assert!((midnight - (sunset + night / 2)).abs() <= 1, "{midnight}");
    assert!((last - (sunset + night * 2 / 3)).abs() <= 1, "{last}");
    params.method.midnight = MidnightMode::SunsetToFajr;
    let standard = times(d, lat, lon, &zone, &params);
    assert!(standard.get(Prayer::Midnight).unwrap() < t.get(Prayer::Midnight).unwrap());
}

#[test]
fn skipped_civil_date_does_not_duplicate_the_next_schedule() {
    let zone = tz("Pacific/Apia");
    let apia = Coordinates::new(-13.83, -171.75).unwrap();
    let mut params = Params::new(Method::Mwl);
    params.rounding = Rounding::None;
    let dates: Vec<_> = rs_salah::days(
        date(2011, 12, 29),
        date(2011, 12, 31),
        &apia,
        &zone,
        &params,
    )
    .collect();
    assert_eq!(dates.len(), 3);
    assert_eq!(dates[1], Err(Error::SkippedDate(date(2011, 12, 30))));
    for (index, expected) in [(0, date(2011, 12, 29)), (2, date(2011, 12, 31))] {
        assert_eq!(
            dates[index]
                .as_ref()
                .unwrap()
                .get(Prayer::Dhuhr)
                .unwrap()
                .date(),
            expected
        );
    }
    let start = secs(dates[0].as_ref().unwrap().get(Prayer::Sunset).unwrap());
    let end = secs(dates[2].as_ref().unwrap().get(Prayer::Fajr).unwrap());
    let mid = secs(dates[0].as_ref().unwrap().get(Prayer::Midnight).unwrap());
    assert!((mid - (start + end) / 2).abs() <= 1);
}

#[test]
fn fixed_isha_interval_precedes_independent_display_adjustments() {
    let zone = tz("Asia/Riyadh");
    let mut params = Params::new(Method::UmmAlQura);
    params.extra.maghrib = 10;
    params.extra.isha = 2;
    for (ramadan, interval) in [(false, 90), (true, 120)] {
        params.ramadan = ramadan;
        let t = times(date(2026, 12, 1), 21.42, 39.83, &zone, &params);
        let gap = secs(t.get(Prayer::Isha).unwrap()) - secs(t.get(Prayer::Maghrib).unwrap());
        assert_eq!(gap, (interval + 2 - 10) * 60);
    }
}

/// A day's worth of adjustment (which could move the night's end before
/// sunset) is rejected up front.
#[test]
fn a_day_long_adjustment_is_rejected() {
    let mut params = Params::new(Method::Mwl);
    params.extra.fajr = -24 * 60;
    let coords = Coordinates::new(36.8, 10.18).unwrap();
    assert!(matches!(
        PrayerTimes::compute(date(2026, 2, 1), &coords, &tz("Africa/Tunis"), &params),
        Err(Error::InvalidParams(_))
    ));
}

/// Minute adjustments stop at the neighbouring prayer instead of crossing it:
/// sunrise −60 min next to a Fajr shortly before sunrise, and Dhuhr
/// +120 min against an Asr shortly after transit, near the polar day.
#[test]
fn adjustments_never_reorder_prayers() {
    let zone = tz("Europe/Oslo");
    // Fajr is 16 and 7 min before sunrise on the summer dates, Asr 3 and
    // 8 min after Dhuhr on the winter ones.
    for d in [
        date(2026, 5, 20),
        date(2026, 7, 20),
        date(2026, 1, 12),
        date(2026, 1, 15),
    ] {
        let mut params = Params::new(Method::Turkey);
        params.rounding = Rounding::None;
        params.extra.sunrise = -60;
        params.extra.dhuhr = 120;
        let t = times(d, 68.0, 15.0, &zone, &params);
        let s = |p| t.get(p).map(secs);
        if let (Some(f), Some(r)) = (s(Prayer::Fajr), s(Prayer::Sunrise)) {
            assert!(f < r, "{d}: Fajr {f} sunrise {r}");
        }
        if let (Some(dh), Some(a)) = (s(Prayer::Dhuhr), s(Prayer::Asr)) {
            assert!(dh < a, "{d}: Dhuhr {dh} Asr {a}");
        }
    }
    // Ordinary latitudes: adjustments apply in full.
    let mut params = Params::new(Method::Mwl);
    params.rounding = Rounding::None;
    params.extra.dhuhr = 5;
    let moved = times(date(2026, 3, 1), 36.8, 10.2, &tz("Africa/Tunis"), &params);
    let mut plain = Params::new(Method::Mwl);
    plain.rounding = Rounding::None;
    let plain = times(date(2026, 3, 1), 36.8, 10.2, &tz("Africa/Tunis"), &plain);
    assert_eq!(
        secs(moved.get(Prayer::Dhuhr).unwrap()) - secs(plain.get(Prayer::Dhuhr).unwrap()),
        300
    );
}

/// Impossible adjustments and intervals are rejected.
#[test]
fn parameter_bounds() {
    let zone = tz("Africa/Tunis");
    let coords = Coordinates::new(36.8, 10.2).unwrap();
    let d = date(2026, 3, 1);
    let mut params = Params::new(Method::Mwl);
    params.extra.isha = 181;
    assert!(matches!(
        PrayerTimes::compute(d, &coords, &zone, &params),
        Err(Error::InvalidParams(_))
    ));
    params.extra.isha = 180;
    assert!(PrayerTimes::compute(d, &coords, &zone, &params).is_ok());
    let mut params = Params::new(Method::UmmAlQura);
    params.method.isha = rs_salah::IshaRule::Interval {
        minutes: 301,
        ramadan_minutes: None,
    };
    assert!(matches!(
        PrayerTimes::compute(d, &coords, &zone, &params),
        Err(Error::InvalidParams(_))
    ));
    let mut params = Params::new(Method::Mwl);
    params.method.maghrib = rs_salah::MaghribRule::Interval(121);
    assert!(matches!(
        PrayerTimes::compute(d, &coords, &zone, &params),
        Err(Error::InvalidParams(_))
    ));
}

#[test]
fn adjacent_daytime_adjustments_stay_in_order() {
    let zone = tz("Europe/Oslo");
    for minutes in [120, -180] {
        let mut params = Params::new(Method::Mwl);
        params.extra.dhuhr = minutes;
        params.extra.asr = minutes;
        let t = times(date(2026, 1, 15), 67.28, 14.4, &zone, &params);
        for pair in [Prayer::Sunrise, Prayer::Dhuhr, Prayer::Asr, Prayer::Sunset].windows(2) {
            assert!(
                t.get(pair[0]).unwrap() < t.get(pair[1]).unwrap(),
                "{minutes}: {pair:?}"
            );
        }
    }
}

#[test]
fn night_divisions_use_next_days_clipped_endpoint() {
    let zone = tz("Africa/Tunis");
    let d = date(2026, 3, 1);
    for (mode, end) in [
        (MidnightMode::SunsetToFajr, Prayer::Fajr),
        (MidnightMode::SunsetToSunrise, Prayer::Sunrise),
    ] {
        let mut params = Params::new(Method::Mwl);
        params.rounding = Rounding::None;
        params.method.midnight = mode;
        match end {
            Prayer::Fajr => params.extra.fajr = 180,
            _ => params.extra.sunrise = -180,
        }
        let t = times(d, 36.8, 10.18, &zone, &params);
        let next = times(d.tomorrow().unwrap(), 36.8, 10.18, &zone, &params);
        let start = secs(t.get(Prayer::Sunset).unwrap());
        let duration = secs(next.get(end).unwrap()) - start;
        for (prayer, delta) in [
            (Prayer::Midnight, duration / 2),
            (Prayer::LastThird, duration * 2 / 3),
        ] {
            assert!(
                (secs(t.get(prayer).unwrap()) - start - delta).abs() <= 1,
                "{mode:?} {prayer:?}"
            );
        }
    }
}

#[test]
fn automatic_isha_reports_an_empty_window() {
    let zone = tz("Europe/Oslo");
    let params = Params::new(Method::Tehran);
    let t = times(date(2026, 5, 4), 69.3, 16.12, &zone, &params);
    assert!(t.get(Prayer::Maghrib).unwrap() > t.get(Prayer::Midnight).unwrap());
    assert!(t.get(Prayer::Isha).is_none());
    assert_eq!(
        t.status(Prayer::Isha),
        TimeStatus::Unavailable(Reason::MaghribAfterMidnight)
    );
}

#[test]
fn polar_night_dhuhr_respects_the_next_available_twilight() {
    let mut params = Params::new(Method::Tehran);
    params.extra.dhuhr = 104;
    params.extra.maghrib = -66;
    let t = times(date(2026, 1, 23), 74.06, 0.0, &TimeZone::UTC, &params);
    assert!(t.get(Prayer::Sunset).is_none());
    assert!(t.get(Prayer::Dhuhr).unwrap() <= t.get(Prayer::Maghrib).unwrap());
}

#[test]
fn automatic_isha_stays_after_sunset_when_maghrib_is_missing() {
    let mut params = Params::new(Method::Tehran);
    params.extra.fajr = -173;
    params.extra.isha = 60;
    let t = times(date(2026, 6, 21), 64.69, 0.0, &TimeZone::UTC, &params);
    assert!(t.get(Prayer::Maghrib).is_none());
    assert!(t.get(Prayer::Isha).unwrap() >= t.get(Prayer::Sunset).unwrap());
}
