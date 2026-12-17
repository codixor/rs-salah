use jiff::{Span, civil::date, tz::TimeZone};
use rs_salah::{Coordinates, Method, Params, PrayerTimes, crescent, parallel};

// Report medians for warmed, equally sized batches. No machine-specific speed assertion.
fn measure<T>(label: &str, mut run: impl FnMut() -> T) {
    use std::{hint::black_box, time::Instant};
    black_box(run());
    let mut samples = [0; 11];
    for sample in &mut samples {
        let start = Instant::now();
        black_box(run());
        *sample = start.elapsed().as_micros();
    }
    samples.sort_unstable();
    println!("{label}: {} us/batch (median of 11)", samples[5]);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let site = Coordinates::new(25.2, 55.27)?;
    let tz = TimeZone::get("Asia/Dubai")?;
    let params = Params::new(Method::Mwl);
    let start = date(2026, 1, 1);
    let mut days = Vec::new();
    for i in 0..365 {
        days.push((start.checked_add(Span::new().days(i))?, &site, &tz, &params));
    }
    let evenings: Vec<_> = days.iter().map(|&(d, c, z, _)| (d, c, z)).collect();
    let prayers = || {
        days.iter()
            .map(|&(d, c, z, p)| PrayerTimes::compute(d, c, z, p))
            .collect::<Vec<_>>()
    };
    let forecasts = || {
        evenings
            .iter()
            .map(|&(d, c, z)| crescent::forecast(d, c, z))
            .collect::<Vec<_>>()
    };
    assert_eq!(prayers(), parallel::prayer_times(&days));
    assert_eq!(forecasts(), parallel::forecasts(&evenings));
    measure("365 prayers serial", prayers);
    measure("365 prayers parallel", || parallel::prayer_times(&days));
    measure("365 forecasts serial", forecasts);
    measure("365 forecasts parallel", || parallel::forecasts(&evenings));
    Ok(())
}
