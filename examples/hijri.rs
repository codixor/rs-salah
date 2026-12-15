//! Look up a local daytime and annual observances from the bundle or a replacement snapshot.
#[path = "common/calendar.rs"]
mod calendar;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: hijri AUTHORITY YYYY-MM-DD [snapshot.tsv|snapshot.bin|--live-calendar DIR] [--mawlid 12|17|off]";
    let id = args.next().ok_or(usage)?;
    let day = args.next().ok_or(usage)?.parse()?;
    let mut path = None;
    let mut mawlid = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--mawlid" if mawlid.is_none() => mawlid = Some(args.next().ok_or(usage)?),
            "--live-calendar" if path.is_none() => {
                path = Some(calendar::Input::Live(args.next().ok_or(usage)?))
            }
            value if !value.starts_with("--") && path.is_none() => {
                path = Some(calendar::Input::File(arg))
            }
            _ => return Err(usage.into()),
        }
    }
    let mawlid = calendar::mawlid(mawlid.as_deref())?;
    let calendar = calendar::load(&id, path.as_ref())?;
    let d = calendar.on(day)?;
    calendar::show("Daytime", d);
    calendar::show_year(&calendar, d, mawlid)
}
