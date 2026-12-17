#![allow(clippy::unwrap_used)]
use jiff::{Timestamp, civil::date, tz::TimeZone};
use rs_salah::hijri::{ANNOUNCEMENTS, Basis, CalendarError, Eid, HijriCalendar};
use rs_salah::{Coordinates, Method, Params, Prayer, PrayerTimes, Rounding};

#[test]
fn civil_epoch_leap_cycle_and_bounds() {
    let c = HijriCalendar::tabular();
    assert_eq!(c.gregorian(1, 1, 1).unwrap().gregorian, date(622, 7, 19));
    assert_eq!(
        c.gregorian(1445, 9, 1).unwrap().gregorian,
        date(2024, 3, 11)
    );
    assert_eq!(
        c.gregorian(1445, 10, 1).unwrap().gregorian,
        date(2024, 4, 10)
    );
    for y in 1..=30 {
        let leap = [2, 5, 7, 10, 13, 16, 18, 21, 24, 26, 29].contains(&y);
        assert_eq!(c.gregorian(y, 12, 30).is_ok(), leap);
    }
    assert!(c.on(date(622, 7, 18)).is_err());
    for (y, m, d) in [
        (0, 1, 1),
        (9001, 1, 1),
        (1, 0, 1),
        (1, 13, 1),
        (1, 1, 0),
        (1, 2, 30),
        (1, 1, 31),
    ] {
        assert!(c.gregorian(y, m, d).is_err());
    }
    let last = c.gregorian(9000, 12, 29).unwrap();
    assert_eq!(c.on(last.gregorian).unwrap(), last);
    assert_eq!(c.eid(1447, Eid::Fitr).unwrap().basis, Basis::Estimated);
    assert!(c.announced_eid(1447, Eid::Fitr).unwrap().is_none());
}

#[test]
fn two_festivals_follow_the_selected_authority() {
    for (id, fitr, adha) in [
        ("ae", 20, 27),
        ("SG", 21, 27),
        ("ID", 21, 27),
        ("BD", 21, 28),
        ("SA", 20, 27),
    ] {
        let c = HijriCalendar::bundled(id).unwrap();
        for (eid, d) in [
            (Eid::Fitr, date(2026, 3, fitr)),
            (Eid::Adha, date(2026, 5, adha)),
        ] {
            let result = c.announced_eid(1447, eid).unwrap().unwrap();
            assert_eq!(result.gregorian, d);
            assert_eq!(result.eid(), Some(eid));
            assert_eq!(c.on(d).unwrap(), result);
            assert!(matches!(result.basis,Basis::Announced{authority,source,..}
                if authority.eq_ignore_ascii_case(id) && source.starts_with("https://")));
        }
        assert!(c.announced_eid(1448, Eid::Fitr).unwrap().is_none());
    }
    assert!(matches!(
        HijriCalendar::bundled("unknown"),
        Err(CalendarError::UnknownAuthority)
    ));
}

#[test]
fn local_sunset_changes_the_date_at_the_second_and_isha_uses_the_evening() {
    let c = HijriCalendar::bundled("AE").unwrap();
    let tz = TimeZone::get("Asia/Dubai").unwrap();
    let coords = Coordinates::new(25.2048, 55.2708).unwrap();
    let mut params = Params::new(Method::Mwl);
    params.rounding = Rounding::None;
    let prayers = PrayerTimes::compute(date(2026, 3, 19), &coords, &tz, &params).unwrap();
    let t = prayers.get(Prayer::Sunset).unwrap().timestamp();
    let before = Timestamp::new(t.as_second() - 1, 999_999_999).unwrap();
    let last = c.at(before, &coords, &tz).unwrap();
    assert!(last.is_ramadan());
    assert_eq!(last.day, 30);
    assert!(matches!(
        last.basis,
        Basis::Announced {
            next_source: Some(_),
            ..
        }
    ));
    assert_eq!(c.at(t, &coords, &tz).unwrap().eid(), Some(Eid::Fitr));
    assert!(c.evening(date(2026, 2, 17)).unwrap().is_ramadan());
    assert!(!c.evening(date(2026, 3, 19)).unwrap().is_ramadan());
    let after_midnight = tz.to_timestamp(date(2026, 3, 20).at(0, 1, 0, 0)).unwrap();
    assert_eq!(
        c.at(after_midnight, &coords, &tz).unwrap(),
        c.on(date(2026, 3, 20)).unwrap()
    );
}

#[test]
fn no_invented_polar_sunset() {
    let at = "2026-06-21T12:00:00Z".parse().unwrap();
    let coords = Coordinates::new(89.0, 0.0).unwrap();
    assert_eq!(
        HijriCalendar::tabular().at(at, &coords, &TimeZone::UTC),
        Err(CalendarError::NoSunset)
    );
}

#[test]
fn unconfirmed_day_thirty_and_corrected_snapshot() {
    let row = "XX\t1447\t9\t2026-02-18\tdecision\thttps://example.org/ramadan";
    let c = HijriCalendar::from_tsv("xx", row).unwrap();
    assert!(matches!(
        c.on(date(2026, 3, 18)).unwrap().basis,
        Basis::Announced { .. }
    ));
    assert_eq!(c.on(date(2026, 3, 19)).unwrap().basis, Basis::Estimated);
    assert!(c.announced_eid(1447, Eid::Fitr).unwrap().is_none());
    for d in [19, 20] {
        let data =
            format!("XX\t1447\t10\t2026-03-{d}\tdecision\thttps://example.org/shawwal\n{row}");
        let updated = HijriCalendar::from_tsv("XX", &data).unwrap();
        assert_eq!(
            updated
                .announced_eid(1447, Eid::Fitr)
                .unwrap()
                .unwrap()
                .gregorian,
            date(2026, 3, d)
        );
    }
}

#[test]
fn invalid_or_conflicting_records_reject_the_entire_update() {
    let row = "XX\t1447\t9\t2026-02-18\tdecision\thttps://example.org/a";
    for bad in [
        row,
        "xx\t1447\t09\t2026-02-19\tdecision\thttps://example.org/b",
        "XX\t1447\t10\t2026-03-18\tdecision\thttps://example.org/b",
        "XX\t1447\t10\t2026-03-21\tdecision\thttps://example.org/b",
        "XX\t1447\t11\t2026-04-12\tdecision\thttps://example.org/b",
        "XX\t1447\t13\t2026-05-02\tdecision\thttps://example.org/b",
        "YY\t1447\t9\t2026-02-30\tdecision\thttps://example.org/b",
        "YY\t1447\t9\t2026-02-19\tdecision\thttp://example.org/b",
        "bad",
    ] {
        assert!(matches!(
            HijriCalendar::from_tsv("XX", &format!("{row}\n{bad}")),
            Err(CalendarError::InvalidRecord { line: 2 })
        ));
    }
}

#[test]
fn every_bundled_start_round_trips_and_gaps_stay_29_or_30_days() {
    for line in ANNOUNCEMENTS
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let fields: Vec<_> = line.split('\t').collect();
        let c = HijriCalendar::bundled(fields[0]).unwrap();
        let year = fields[1].parse().unwrap();
        let month = fields[2].parse().unwrap();
        let d = c.gregorian(year, month, 1).unwrap();
        assert_eq!(d.gregorian.to_string(), fields[3]);
        let (kind, source) = match d.basis {
            Basis::Announced { source, .. } => ("decision", source),
            Basis::PublishedCalendar { source, .. } => ("calendar", source),
            Basis::Estimated | Basis::Predicted { .. } => {
                panic!("recorded start classified as an estimate")
            }
        };
        assert_eq!((kind, source), (fields[4], fields[5]));
        assert_eq!(c.on(d.gregorian).unwrap(), d);
        for y in year - 1..=year + 1 {
            for m in 1..=12 {
                let first = c.gregorian(y, m, 1).unwrap();
                let prev = c.on(first.gregorian.yesterday().unwrap()).unwrap();
                assert!(matches!(prev.day, 29 | 30));
                assert_eq!(c.gregorian(prev.year, prev.month, prev.day).unwrap(), prev);
                assert_eq!(c.on(first.gregorian).unwrap(), first);
            }
        }
    }
}

#[test]
fn published_timetables_are_distinct_from_final_decisions() {
    let uae = HijriCalendar::bundled("AE").unwrap();
    assert_eq!(
        uae.gregorian(1448, 9, 1).unwrap().gregorian,
        date(2027, 2, 8)
    );
    let today = uae.on(date(2026, 12, 4)).unwrap();
    assert_eq!((today.year, today.month, today.day), (1448, 6, 24));
    assert!(matches!(today.basis, Basis::PublishedCalendar { .. }));
    for (id, fitr, adha) in [("AE", 10, 16), ("TR", 9, 16), ("SG", 10, 17)] {
        let c = HijriCalendar::bundled(id).unwrap();
        for (eid, date) in [
            (Eid::Fitr, date(2027, 3, fitr)),
            (Eid::Adha, date(2027, 5, adha)),
        ] {
            let d = c.eid(1448, eid).unwrap();
            assert_eq!(d.gregorian, date);
            assert!(matches!(d.basis, Basis::PublishedCalendar { .. }));
            assert!(c.announced_eid(1448, eid).unwrap().is_none());
        }
    }
    let data = "XX\t1447\t9\t2026-02-18\tdecision\thttps://example.org/a\nXX\t1447\t10\t2026-03-20\tcalendar\thttps://example.org/b";
    let c = HijriCalendar::from_tsv("XX", data).unwrap();
    assert!(matches!(
        c.on(date(2026, 3, 19)).unwrap().basis,
        Basis::PublishedCalendar {
            next_source: Some(_),
            ..
        }
    ));
}

#[test]
fn an_after_midnight_sunset_does_not_advance_twice() {
    let tz = TimeZone::get("Atlantic/Reykjavik").unwrap();
    let coords = Coordinates::new(65.1, -24.0).unwrap();
    let mut params = Params::new(Method::Mwl);
    params.rounding = Rounding::None;
    let day = date(2026, 6, 21);
    let times = PrayerTimes::compute(day, &coords, &tz, &params).unwrap();
    let sunset = times.get(Prayer::Sunset).unwrap();
    assert_eq!(sunset.date(), day.tomorrow().unwrap());
    let c = HijriCalendar::tabular();
    let before = Timestamp::from_second(sunset.timestamp().as_second() - 1).unwrap();
    assert_eq!(c.at(before, &coords, &tz).unwrap(), c.on(day).unwrap());
    assert_eq!(
        c.at(sunset.timestamp(), &coords, &tz).unwrap(),
        c.evening(day).unwrap()
    );
}

#[test]
fn current_month_can_differ_even_when_eid_agrees() {
    let eg = HijriCalendar::bundled("EG").unwrap();
    let ma = HijriCalendar::bundled("MA").unwrap();
    let d = date(2026, 10, 12);
    assert_eq!((eg.on(d).unwrap().month, eg.on(d).unwrap().day), (5, 1));
    assert_eq!((ma.on(d).unwrap().month, ma.on(d).unwrap().day), (4, 30));
    for c in [&eg, &ma] {
        let d = c.on(date(2026, 12, 4)).unwrap();
        assert_eq!((d.year, d.month, d.day), (1448, 6, 24));
        assert!(matches!(d.basis, Basis::Announced { .. }));
    }
}

#[test]
fn complete_civil_cycle_round_trips_without_gaps() {
    let c = HijriCalendar::tabular();
    let mut day = c.gregorian(1441, 1, 1).unwrap().gregorian;
    for _ in 0..10631 {
        let d = c.on(day).unwrap();
        assert_eq!(c.gregorian(d.year, d.month, d.day).unwrap(), d);
        day = day.tomorrow().unwrap();
    }
    assert_eq!(day, c.gregorian(1471, 1, 1).unwrap().gregorian);
}

#[test]
fn arab_country_coverage_and_authority_boundaries() {
    let data = ANNOUNCEMENTS.as_bytes();
    for id in "AE BH DJ DZ EG JO KM KW MA MR OM PS QA SA SD SO SY TN".split_whitespace() {
        assert!(HijriCalendar::bundled(id).is_ok(), "{id}");
        assert_eq!(
            HijriCalendar::authorities_for_country(id, data).unwrap(),
            [id]
        );
    }
    for (country, id) in [
        ("iq", "IQ-SUNNI"),
        ("lb", "LB-DAR"),
        ("ly", "LY-COUNCIL"),
        ("ye", "YE-ADEN"),
    ] {
        assert_eq!(
            HijriCalendar::authorities_for_country(country, data).unwrap(),
            [id]
        );
        assert!(matches!(
            HijriCalendar::bundled(country),
            Err(CalendarError::UnknownAuthority)
        ));
    }
    let custom=b"LB-Z\t1447\t9\t2026-02-18\tdecision\thttps://example.org/z\nLBA\t1447\t9\t2026-02-18\tdecision\thttps://example.org/b\nLB-A\t1447\t9\t2026-02-19\tdecision\thttps://example.org/a";
    assert_eq!(
        HijriCalendar::authorities_for_country("LB", custom).unwrap(),
        ["LB-A", "LB-Z"]
    );
    assert!(
        HijriCalendar::authorities_for_country("L", custom)
            .unwrap()
            .is_empty()
    );
    assert!(HijriCalendar::authorities_for_country("LB", b"bad").is_err());
    #[cfg(feature = "hijri-pack")]
    {
        let bin = rs_salah::hijri::pack::encode(std::str::from_utf8(custom).unwrap()).unwrap();
        assert_eq!(
            HijriCalendar::authorities_for_country("lb", &bin).unwrap(),
            ["LB-A", "LB-Z"]
        );
    }
}

#[test]
fn new_evidence_preserves_local_differences_and_planning_status() {
    for (id, day) in [
        ("KW", 18),
        ("LB-DAR", 18),
        ("SO", 18),
        ("SD", 18),
        ("KM", 19),
        ("DZ", 19),
        ("MR", 19),
        ("TN", 19),
    ] {
        let c = HijriCalendar::bundled(id).unwrap();
        let start = c.gregorian(1447, 9, 1).unwrap();
        assert_eq!(start.gregorian, date(2026, 2, day), "{id}");
        assert!(matches!(start.basis, Basis::Announced { .. }));
    }
    let dj = HijriCalendar::bundled("DJ").unwrap();
    assert!(matches!(
        dj.gregorian(1448, 1, 1).unwrap().basis,
        Basis::PublishedCalendar { .. }
    ));
    let sa = HijriCalendar::bundled("SA").unwrap();
    assert!(matches!(
        sa.gregorian(1448, 1, 1).unwrap().basis,
        Basis::Announced { .. }
    ));
    for month in 2..=12 {
        assert!(matches!(
            sa.gregorian(1448, month, 1).unwrap().basis,
            Basis::PublishedCalendar { .. }
        ));
    }
    assert_eq!(sa.eid(1448, Eid::Fitr).unwrap().gregorian, date(2027, 3, 9));
    assert!(sa.announced_eid(1448, Eid::Fitr).unwrap().is_none());
}

#[test]
fn apia_skips_a_civil_label_only_at_sunset() {
    let tz = TimeZone::get("Pacific/Apia").unwrap();
    let coords = Coordinates::new(-13.83, -171.75).unwrap();
    let c = HijriCalendar::tabular();
    let mut params = Params::new(Method::Mwl);
    params.rounding = Rounding::None;
    let thursday = date(2011, 12, 29);
    let skipped = date(2011, 12, 30);
    let saturday = date(2011, 12, 31);
    let expected = c.on(saturday).unwrap();
    assert_eq!(c.evening_in(thursday, &tz).unwrap(), expected);
    assert!(
        matches!(c.evening_in(skipped,&tz),Err(CalendarError::Solar(rs_salah::Error::SkippedDate(d))) if d == skipped)
    );
    assert_eq!(c.evening(thursday).unwrap(), c.on(skipped).unwrap());
    for instant in ["2011-12-30T09:59:59Z", "2011-12-30T10:00:00Z"] {
        assert_eq!(
            c.at(instant.parse().unwrap(), &coords, &tz).unwrap(),
            expected
        );
    }
    for (day, next) in [(thursday, saturday), (saturday, date(2012, 1, 1))] {
        let times = PrayerTimes::compute(day, &coords, &tz, &params).unwrap();
        let sunset = times.get(Prayer::Sunset).unwrap().timestamp();
        let before = Timestamp::from_second(sunset.as_second() - 1).unwrap();
        assert_eq!(c.at(before, &coords, &tz).unwrap(), c.on(day).unwrap());
        assert_eq!(c.at(sunset, &coords, &tz).unwrap(), c.on(next).unwrap());
    }
}
