//! Today's prayer times in London with the Muslim World League method.
//!
//! ```text
//! cargo run --example today
//! ```

use jiff::tz::TimeZone;
use rs_salah::{Coordinates, Madhab, Method, Params, Prayer, PrayerTimes, TimeStatus};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let coords = Coordinates::new(51.5074, -0.1278)?;
    let tz = TimeZone::get("Europe/London")?;
    let now = jiff::Timestamp::now();
    let today = now.to_zoned_datetime(tz.clone()).date();

    let mut params = Params::new(Method::Mwl);
    params.madhab = Madhab::Shafi;

    let times = PrayerTimes::compute(today, &coords, &tz, &params)?;
    println!("London, {today} (MWL)");
    for prayer in [
        Prayer::Fajr,
        Prayer::Sunrise,
        Prayer::Dhuhr,
        Prayer::Asr,
        Prayer::Maghrib,
        Prayer::Isha,
        Prayer::Midnight,
        Prayer::LastThird,
    ] {
        let name = format!("{prayer:?}");
        match (times.get(prayer), times.status(prayer)) {
            (Some(t), TimeStatus::Computed) => println!("{name:<10} {}", t.strftime("%H:%M")),
            (Some(t), how) => println!("{name:<10} {}  ({how:?})", t.strftime("%H:%M")),
            (None, why) => println!("{name:<10} --:--  ({why:?})"),
        }
    }

    if let Some((prayer, at)) = times.next(now) {
        println!("Next: {prayer:?} at {}", at.strftime("%H:%M"));
    }
    Ok(())
}
