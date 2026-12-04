//! Look up a local daytime and both Eid dates from the bundle or a replacement TSV.
#[path = "common/calendar.rs"]
mod calendar;
use calendar::show;
use rs_salah::hijri::Eid;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: hijri AUTHORITY YYYY-MM-DD [trusted-months.tsv]";
    let id = args.next().ok_or(usage)?;
    let day = args.next().ok_or(usage)?.parse()?;
    let calendar = calendar::load(&id, args.next().as_deref())?;
    if args.next().is_some() {
        return Err(usage.into());
    }
    let d = calendar.on(day)?;
    show("Daytime", d);
    show("Eid al-Fitr", calendar.eid(d.year, Eid::Fitr)?);
    show("Eid al-Adha", calendar.eid(d.year, Eid::Adha)?);
    Ok(())
}
