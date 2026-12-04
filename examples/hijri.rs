//! Look up a local daytime and both Eid dates from the bundle or a replacement TSV.
use rs_salah::hijri::{Basis, Eid, HijriCalendar, HijriDate};

fn show(label: &str, d: HijriDate<'_>) {
    println!(
        "{label}  {}  {:04}-{:02}-{:02} AH",
        d.gregorian, d.year, d.month, d.day
    );
    match d.basis {
        Basis::Predicted {
            criterion,
            adjusted,
        } => println!("  Predicted by {criterion:?}, adjusted {adjusted}"),
        Basis::Estimated => println!("  Estimated. Await the local decision."),
        Basis::PublishedCalendar {
            authority,
            source,
            next_source,
        } => {
            println!("  Published {authority} timetable  {source}");
            if let Some(other) = next_source {
                println!("  Following month  {other}");
            }
        }
        Basis::Announced {
            authority,
            source,
            next_source,
        } => {
            println!("  Based on {authority} month start  {source}");
            if let Some(other) = next_source {
                println!("  Following month  {other}");
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: hijri AUTHORITY YYYY-MM-DD [trusted-months.tsv]";
    let id = args.next().ok_or(usage)?;
    let day = args.next().ok_or(usage)?.parse()?;
    let calendar = match args.next() {
        Some(path) => HijriCalendar::from_tsv(&id, &std::fs::read_to_string(path)?)?,
        None if id == "tabular" => HijriCalendar::tabular(),
        None => HijriCalendar::bundled(&id)?,
    };
    if args.next().is_some() {
        return Err(usage.into());
    }
    let d = calendar.on(day)?;
    show("Daytime", d);
    show("Eid al-Fitr", calendar.eid(d.year, Eid::Fitr)?);
    show("Eid al-Adha", calendar.eid(d.year, Eid::Adha)?);
    Ok(())
}
