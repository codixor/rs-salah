#![allow(clippy::unwrap_used)]
use jiff::civil::date;
use jiff::tz::TimeZone;
use jiff::{Span, Timestamp};
use rs_salah::{Coordinates, Method, Params, Prayer, PrayerTimes, days};

fn tunis() -> (Coordinates, TimeZone, Params) {
    (
        Coordinates::new(36.8065, 10.1815).unwrap(),
        TimeZone::get("Africa/Tunis").unwrap(),
        Params::new(Method::Mwl),
    )
}

#[test]
fn current_next() {
    let (c, tz, p) = tunis();
    let t = PrayerTimes::compute(date(2026, 6, 1), &c, &tz, &p).unwrap();
    let ts = |x: Prayer| t.get(x).unwrap().timestamp();
    let at = ts(Prayer::Dhuhr)
        .checked_add(Span::new().seconds(1))
        .unwrap();
    assert_eq!(t.current(at), Some(Prayer::Dhuhr));
    let (n, z) = t.next(at).unwrap();
    assert_eq!(n, Prayer::Asr);
    assert_eq!(z.timestamp(), ts(Prayer::Asr));
    // before Fajr
    let before = ts(Prayer::Fajr)
        .checked_sub(Span::new().seconds(1))
        .unwrap();
    assert_eq!(t.current(before), None);
    assert_eq!(t.next(before).unwrap().0, Prayer::Fajr);
    // exactly at Dhuhr: current Dhuhr, next strictly later
    assert_eq!(t.current(ts(Prayer::Dhuhr)), Some(Prayer::Dhuhr));
    assert_eq!(t.next(ts(Prayer::Dhuhr)).unwrap().0, Prayer::Asr);
    // after Isha
    let after = ts(Prayer::Isha)
        .checked_add(Span::new().seconds(1))
        .unwrap();
    assert_eq!(t.current(after), Some(Prayer::Isha));
    assert!(t.next(after).is_none());
    let _ = Timestamp::UNIX_EPOCH;
}

#[test]
fn days_range() {
    let (c, tz, p) = tunis();
    let v: Vec<_> = days(date(2026, 1, 1), date(2026, 12, 31), &c, &tz, &p).collect();
    assert_eq!(v.len(), 365);
    assert!(v.iter().all(Result::is_ok));
    assert_eq!(v[0].as_ref().unwrap().date(), date(2026, 1, 1));
    assert_eq!(
        days(date(2026, 3, 2), date(2026, 3, 1), &c, &tz, &p).count(),
        0
    );
    let r: Vec<_> = days(date(1899, 12, 30), date(1900, 1, 1), &c, &tz, &p).collect();
    assert_eq!(r.len(), 3);
    assert!(r[0].is_err() && r[1].is_err() && r[2].is_ok());
}
