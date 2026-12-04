use rs_salah::hijri::{Basis, CalendarError, HijriCalendar, HijriDate};
use std::error::Error;

pub fn load(id: &str, path: Option<&str>) -> Result<HijriCalendar, Box<dyn Error>> {
    if id == "tabular" {
        if path.is_some() {
            return Err("choose an authority to use a calendar file".into());
        }
        return Ok(HijriCalendar::tabular());
    }
    let calendar = match path {
        Some(path) => HijriCalendar::from_tsv(id, &std::fs::read_to_string(path)?),
        None => HijriCalendar::bundled(id),
    };
    match calendar {
        Err(CalendarError::UnknownAuthority) => Err(format!(
            "no Hijri records for {id}. Choose an authority with records or explicitly select tabular for estimates"
        ).into()),
        result => Ok(result?),
    }
}

pub fn show(label: &str, d: HijriDate<'_>) {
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
