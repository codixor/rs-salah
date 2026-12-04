//! Inspect both visibility tests and the resulting Eid estimates at a site.
use jiff::{civil::Date, tz::TimeZone};
use rs_salah::{
    Coordinates,
    crescent::{Criterion, forecast},
    hijri::{Eid, HijriCalendar},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !(5..=6).contains(&args.len()) {
        return Err(
            "usage: crescent YYYY-MM-DD LAT LON ZONE AUTHORITY|- [hijri.tsv|hijri.bin]".into(),
        );
    }
    let day: Date = args[0].parse()?;
    let site = Coordinates::new(args[1].parse()?, args[2].parse()?)?;
    let tz = TimeZone::get(&args[3])?;
    let calendar = match (args[4].as_str(), args.get(5)) {
        ("-", None) => HijriCalendar::tabular(),
        ("-", Some(_)) => return Err("a snapshot needs an authority".into()),
        (id, None) => HijriCalendar::bundled(id)?,
        (id, Some(path)) => HijriCalendar::from_snapshot(id, &std::fs::read(path)?)?,
    };
    println!("Evening {day}  {:#?}", forecast(day, &site, &tz)?);
    let year = calendar.evening(day)?.year;
    for policy in [Criterion::YallopUnaided, Criterion::OdehUnaided] {
        let projected = calendar.with_visibility(year, &site, &tz, policy)?;
        let evening = projected.evening(day)?;
        println!(
            "{policy:?}  evening {}-{:02}-{:02} AH  {:?}",
            evening.year, evening.month, evening.day, evening.basis
        );
        for eid in [Eid::Fitr, Eid::Adha] {
            let d = projected.eid(evening.year, eid)?;
            println!("  {eid:?}  {}  {:?}", d.gregorian, d.basis);
        }
    }
    Ok(())
}
