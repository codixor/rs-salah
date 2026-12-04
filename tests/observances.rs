use jiff::{civil::date, tz::TimeZone};
use rs_salah::{
    Coordinates,
    hijri::{Basis, CalendarError, Eid, HijriCalendar, MawlidDate, Observance},
};

#[test]
fn annual_dates_are_ordered_unique_and_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    let calendar = HijriCalendar::tabular();
    for choice in [
        None,
        Some(MawlidDate::Twelfth),
        Some(MawlidDate::Seventeenth),
    ] {
        let mut expected = vec![
            (1, 1),
            (1, 9),
            (1, 10),
            (7, 27),
            (8, 15),
            (9, 1),
            (9, 17),
            (9, 27),
            (10, 1),
            (12, 8),
            (12, 9),
            (12, 10),
            (12, 11),
            (12, 12),
            (12, 13),
        ];
        if let Some(day) = choice {
            expected.insert(3, (3, if day == MawlidDate::Twelfth { 12 } else { 17 }));
        }
        assert_eq!(
            Observance::annual(choice)
                .map(Observance::month_day)
                .collect::<Vec<_>>(),
            expected
        );
        for event in Observance::annual(choice) {
            for year in [1, 1448, 9000] {
                let d = calendar.observance(year, event)?;
                assert_eq!(d.basis, Basis::Estimated);
                assert_eq!(calendar.on(d.gregorian)?.observance(choice), Some(event));
                if let Observance::Eid(eid) = event {
                    assert_eq!(d, calendar.eid(year, eid)?);
                    assert_eq!(d.eid(), Some(eid));
                } else {
                    assert_eq!(d.eid(), None);
                }
            }
        }
    }
    assert_eq!(
        calendar.observance(0, Observance::NewYear),
        Err(CalendarError::InvalidDate)
    );
    assert_eq!(
        calendar
            .gregorian(1448, 3, 13)?
            .observance(Some(MawlidDate::Twelfth)),
        None
    );
    Ok(())
}

#[test]
fn singapore_matches_muis_key_dates_for_2026() -> Result<(), Box<dyn std::error::Error>> {
    let c = HijriCalendar::bundled("SG")?;
    for (year, event, month, day) in [
        (1447, Observance::MidShaban, 2, 3),
        (1447, Observance::RamadanStart, 2, 19),
        (1447, Observance::NuzulQuran, 3, 7),
        (1447, Observance::Eid(Eid::Fitr), 3, 21),
        (1447, Observance::Arafah, 5, 26),
        (1447, Observance::Eid(Eid::Adha), 5, 27),
        (1448, Observance::NewYear, 6, 17),
        (1448, Observance::Ashura, 6, 26),
        (1448, Observance::Mawlid(MawlidDate::Twelfth), 8, 25),
    ] {
        assert_eq!(
            c.observance(year, event)?.gregorian,
            date(2026, month, day),
            "{event}"
        );
    }
    Ok(())
}

#[test]
fn mawlid_convention_is_independent_of_month_evidence() -> Result<(), Box<dyn std::error::Error>> {
    let ae = HijriCalendar::bundled("AE")?;
    let ma = HijriCalendar::bundled("MA")?;
    let twelfth = Observance::Mawlid(MawlidDate::Twelfth);
    let d = ae.observance(1448, twelfth)?;
    assert_eq!(d.gregorian, date(2026, 8, 25));
    assert!(matches!(
        d.basis,
        Basis::PublishedCalendar {
            authority: "AE",
            ..
        }
    ));
    assert!(matches!(
        ma.observance(1448, twelfth)?.basis,
        Basis::Announced {
            authority: "MA",
            ..
        }
    ));
    assert_eq!(d.observance(None), None);
    assert_eq!(d.observance(Some(MawlidDate::Seventeenth)), None);
    let alt = ae.observance(1448, Observance::Mawlid(MawlidDate::Seventeenth))?;
    assert_eq!(alt.gregorian, date(2026, 8, 30));
    assert_eq!(alt.basis, d.basis);
    let replacement = HijriCalendar::from_tsv(
        "AE",
        "AE\t1448\t03\t2026-08-15\tdecision\thttps://example.org/test\n",
    )?;
    assert_eq!(
        replacement.observance(1448, twelfth)?.gregorian,
        date(2026, 8, 26)
    );
    Ok(())
}

#[test]
fn dubai_observances_begin_the_previous_evening() -> Result<(), Box<dyn std::error::Error>> {
    let c = HijriCalendar::bundled("AE")?;
    let coords = Coordinates::new(25.2048, 55.2708)?;
    let tz = TimeZone::get("Asia/Dubai")?;
    let choice = Some(MawlidDate::Twelfth);
    for (day, event) in [
        (date(2026, 8, 24), Observance::Mawlid(MawlidDate::Twelfth)),
        (date(2026, 3, 15), Observance::RamadanNight27),
    ] {
        let noon = c.at(tz.to_timestamp(day.at(12, 0, 0, 0))?, &coords, &tz)?;
        let night = c.at(tz.to_timestamp(day.at(22, 0, 0, 0))?, &coords, &tz)?;
        assert_ne!(noon.observance(choice), Some(event));
        assert_eq!(night.observance(choice), Some(event));
        assert_eq!(night, c.evening(day)?);
    }
    Ok(())
}
