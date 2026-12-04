#![allow(clippy::unwrap_used)]
use jiff::{Timestamp, civil::date, tz::TimeZone};
use rs_salah::{
    Coordinates,
    crescent::{Criterion, Evening, Odeh, Yallop, forecast},
    hijri::{Basis, CalendarError, Eid, HijriCalendar},
};

fn close(actual: f64, expected: f64, tol: f64) {
    assert!((actual - expected).abs() <= tol, "{actual} vs {expected}");
}

#[test]
fn yallop_table_four_record_270() {
    let site = Coordinates::new(15.6, 35.6).unwrap();
    let Evening::VisibleWindow(f) = forecast(
        date(1984, 8, 28),
        &site,
        &TimeZone::get("Africa/Khartoum").unwrap(),
    )
    .unwrap() else {
        panic!()
    };
    close(f.geocentric_arc, 23.5, 0.12);
    close(f.geocentric_elongation, 27.1, 0.12);
    close(f.yallop_width, 1.8, 0.06);
    close(f.q, 2.143, 0.03);
    close(
        (f.moonset.as_second() - f.sunset.as_second()) as f64 / 60.,
        96.,
        1.5,
    );
    assert_eq!(f.yallop, Yallop::A);
}

#[test]
fn odeh_table_six_record_234() {
    let site = Coordinates::new(42.7, -84.5)
        .unwrap()
        .with_elevation(244.)
        .unwrap();
    let Evening::VisibleWindow(f) = forecast(
        date(1987, 4, 28),
        &site,
        &TimeZone::get("America/Detroit").unwrap(),
    )
    .unwrap() else {
        panic!()
    };
    close(f.topocentric_arc, 10.8, 0.2);
    close(f.topocentric_elongation, 11.1, 0.2);
    close(f.odeh_width * 60., 17., 1.);
    close(f.v, 5.37, 0.23);
    assert_eq!(f.odeh, Odeh::B);
    assert!(f.meets(Criterion::OdehOptical));
    assert!(!f.meets(Criterion::OdehUnaided));
}

#[test]
fn conjunction_and_evening_order() {
    let site = Coordinates::new(25.2, 55.27).unwrap();
    let tz = TimeZone::get("Asia/Dubai").unwrap();
    // Odeh section 7.1 gives the geocentric conjunction to a minute.
    let Evening::VisibleWindow(f) = forecast(date(1996, 1, 21), &site, &tz).unwrap() else {
        panic!()
    };
    let reference: Timestamp = "1996-01-20T12:50Z".parse().unwrap();
    assert!((f.conjunction.as_second() - reference.as_second()).abs() < 120);
    assert!(f.conjunction < f.sunset && f.sunset < f.best_time && f.best_time < f.moonset);
    assert!(
        (9 * (f.best_time.as_second() - f.sunset.as_second())
            - 4 * (f.moonset.as_second() - f.sunset.as_second()))
        .abs()
            <= 9
    );
    assert_eq!(
        forecast(date(1996, 1, 19), &site, &tz).unwrap(),
        Evening::OutsideCrescent
    );
    assert_eq!(
        forecast(
            date(2026, 6, 21),
            &Coordinates::new(80., 0.).unwrap(),
            &TimeZone::UTC
        ),
        Err(CalendarError::NoSunset)
    );
}

#[test]
fn authority_first_and_continuous_months() {
    let site = Coordinates::new(25.2, 55.27).unwrap();
    let tz = TimeZone::get("Asia/Dubai").unwrap();
    let c = HijriCalendar::bundled("AE")
        .unwrap()
        .with_visibility(1447, &site, &tz, Criterion::OdehUnaided)
        .unwrap();
    assert_eq!(
        c.announced_eid(1447, Eid::Fitr).unwrap().unwrap().gregorian,
        date(2026, 3, 20)
    );
    assert!(matches!(
        c.eid(1448, Eid::Fitr).unwrap().basis,
        Basis::PublishedCalendar { .. }
    ));
    for model in [
        Criterion::YallopUnaided,
        Criterion::YallopOptical,
        Criterion::OdehUnaided,
        Criterion::OdehOptical,
    ] {
        let c = c.with_visibility(1446, &site, &tz, model).unwrap();
        assert!(c.announced_eid(1446, Eid::Fitr).unwrap().is_none());
        for month in 1..=12 {
            let first = c.gregorian(1446, month, 1).unwrap();
            assert!(matches!(first.basis,Basis::Predicted{criterion,..} if criterion==model));
            let prev = c.on(first.gregorian.yesterday().unwrap()).unwrap();
            assert!(matches!(prev.day, 29 | 30));
            assert_eq!(c.on(first.gregorian).unwrap(), first);
        }
    }
}

#[test]
fn dubai_forecast_and_publication_disagree_without_promoting_either() {
    let site = Coordinates::new(25.2048, 55.2708).unwrap();
    let tz = TimeZone::get("Asia/Dubai").unwrap();
    for policy in [Criterion::YallopUnaided, Criterion::OdehUnaided] {
        let model = HijriCalendar::tabular()
            .with_visibility(1448, &site, &tz, policy)
            .unwrap();
        let published = HijriCalendar::bundled("AE")
            .unwrap()
            .with_visibility(1448, &site, &tz, policy)
            .unwrap();
        assert_eq!(
            model.eid(1448, Eid::Fitr).unwrap().gregorian,
            date(2027, 3, 10)
        );
        assert_eq!(
            model.eid(1448, Eid::Adha).unwrap().gregorian,
            date(2027, 5, 17)
        );
        assert_eq!(
            published.eid(1448, Eid::Adha).unwrap().gregorian,
            date(2027, 5, 16)
        );
        for c in [&model, &published] {
            assert!(c.announced_eid(1448, Eid::Adha).unwrap().is_none());
        }
    }
}

#[test]
fn polar_gap_remains_estimated_and_out_of_range_is_an_error() {
    let pole = Coordinates::new(90., 0.).unwrap();
    let c = HijriCalendar::tabular();
    let p = c
        .with_visibility(1448, &pole, &TimeZone::UTC, Criterion::OdehOptical)
        .unwrap();
    assert_eq!(p.eid(1448, Eid::Adha).unwrap().basis, Basis::Estimated);
    assert!(
        c.with_visibility(100, &pole, &TimeZone::UTC, Criterion::OdehOptical)
            .is_err()
    );
}
