use rs_salah::hijri::{Basis, CalendarError, HijriCalendar, HijriDate, MawlidDate, Observance};
use std::error::Error;

pub enum Input {
    File(String),
    Live(String),
}

pub fn load(id: &str, input: Option<&Input>) -> Result<HijriCalendar, Box<dyn Error>> {
    if id == "tabular" {
        if input.is_some() {
            return Err("choose an authority to use a calendar file".into());
        }
        return Ok(HijriCalendar::tabular());
    }
    let file;
    #[cfg(feature = "hijri-live")]
    let live;
    let data = match input {
        None => rs_salah::hijri::ANNOUNCEMENTS.as_bytes(),
        Some(Input::File(path)) => {
            file = std::fs::read(path)?;
            &file
        }
        Some(Input::Live(dir)) => {
            #[cfg(not(feature = "hijri-live"))]
            return Err(format!("--live-calendar {dir} requires the hijri-live feature").into());
            #[cfg(feature = "hijri-live")]
            {
                live = rs_salah::hijri::pack::LiveCalendar::load(dir);
                eprintln!("Hijri refresh {:?}", live.status());
                live.as_bytes()
            }
        }
    };
    match HijriCalendar::from_snapshot(id, data) {
        Err(CalendarError::UnknownAuthority) => {
            let choices = HijriCalendar::authorities_for_country(id, data)?;
            if !choices.is_empty() {
                return Err(format!("choose a Hijri authority for {id} from this snapshot: {}. Pass the ID as the authority (GeoIP uses --authority).", choices.join(", ")).into());
            }
            Err(format!("no Hijri records for {id}. Choose an authority with records or explicitly select tabular for estimates").into())
        }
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

pub fn mawlid(value: Option<&str>) -> Result<Option<MawlidDate>, Box<dyn Error>> {
    match value.unwrap_or("12") {
        "12" => Ok(Some(MawlidDate::Twelfth)),
        "17" => Ok(Some(MawlidDate::Seventeenth)),
        "off" => Ok(None),
        _ => Err("--mawlid expects 12, 17 or off".into()),
    }
}

pub fn show_year(
    calendar: &HijriCalendar,
    current: HijriDate<'_>,
    mawlid: Option<MawlidDate>,
) -> Result<(), Box<dyn Error>> {
    if let Some(event) = current.observance(mawlid) {
        println!("Current observance  {event}");
    }
    println!(
        "Observances for {} AH (local Gregorian daytime)",
        current.year
    );
    println!("Month evidence describes the date. Public days off depend on local announcements.");
    let mut last_source = None;
    for event in Observance::annual(mawlid) {
        let d = calendar.observance(current.year, event)?;
        let (basis, source) = match d.basis {
            Basis::Announced { source, .. } => ("announced month", Some(source)),
            Basis::PublishedCalendar { source, .. } => ("published calendar", Some(source)),
            Basis::Predicted { .. } => ("visibility prediction", None),
            Basis::Estimated => ("estimate", None),
        };
        let evening = if matches!(
            event,
            Observance::IsraMiraj | Observance::MidShaban | Observance::RamadanNight27
        ) {
            format!(" (night begins at sunset on {})", d.gregorian.yesterday()?)
        } else {
            String::new()
        };
        println!(
            "{}  {:04}-{:02}-{:02} AH  {event}{evening}  [{basis}]",
            d.gregorian, d.year, d.month, d.day
        );
        if let Some(url) = source.filter(|_| source != last_source) {
            println!("  {url}");
        }
        last_source = source;
    }
    Ok(())
}
