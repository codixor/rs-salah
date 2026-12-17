#![cfg(feature = "parallel")]
#![allow(clippy::unwrap_used)]

use jiff::{Span, civil::date, tz::TimeZone};
use rs_salah::{Coordinates, Method, Params, PrayerTimes, crescent, days, parallel};

#[test]
fn annual_calendar_matches_lazy_days_across_leap_day_and_dst() {
    let c = Coordinates::new(48.86, 2.35).unwrap();
    let tz = TimeZone::get("Europe/Paris").unwrap();
    let p = Params::new(Method::Mwl);
    let start = date(2024, 1, 1);
    let jobs: Vec<_> = (0..366)
        .map(|i| (start.checked_add(Span::new().days(i)).unwrap(), &c, &tz, &p))
        .collect();
    let expected: Vec<_> = days(start, date(2024, 12, 31), &c, &tz, &p).collect();
    assert_eq!(parallel::prayer_times(&jobs), expected);
}

#[test]
fn mixed_sites_keep_errors_duplicates_and_input_order() {
    let a = Coordinates::new(-13.83, -171.75).unwrap();
    let b = Coordinates::new(25.2, 55.27).unwrap();
    let apia = TimeZone::get("Pacific/Apia").unwrap();
    let dubai = TimeZone::get("Asia/Dubai").unwrap();
    let p = Params::new(Method::Mwl);
    let mut q = Params::new(Method::UmmAlQura);
    q.ramadan = true;
    let cases = [
        (date(2026, 3, 19), &b, &dubai, &q),
        (date(2011, 12, 30), &a, &apia, &p),
        (date(2026, 3, 18), &a, &apia, &p),
        (date(1200, 1, 1), &b, &dubai, &q),
    ];
    for len in [0, 1, 7, 8, 43] {
        let jobs: Vec<_> = cases.into_iter().cycle().take(len).collect();
        let expected: Vec<_> = jobs
            .iter()
            .map(|&(d, c, t, p)| PrayerTimes::compute(d, c, t, p))
            .collect();
        if len >= 2 {
            assert!(expected[1].is_err());
        }
        assert_eq!(parallel::prayer_times(&jobs), expected);
        let evenings: Vec<_> = jobs.iter().map(|&(d, c, t, _)| (d, c, t)).collect();
        assert_eq!(
            parallel::forecasts(&evenings),
            evenings
                .iter()
                .map(|&(d, c, t)| crescent::forecast(d, c, t))
                .collect::<Vec<_>>()
        );
    }
}
