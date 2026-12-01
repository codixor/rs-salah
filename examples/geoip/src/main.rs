//! Calculate today's prayers at the approximate location of an IP using a local city pack.
#![forbid(unsafe_code)]

use jiff::{Timestamp, tz::TimeZone};
use rs_geoip::{GeoFixWithZone, GeoIpResolver};
use rs_salah::{Coordinates, Method, Params, Prayer, PrayerTimes};
use std::{env, error::Error, net::IpAddr};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const USAGE: &str = "usage: rs-salah-geoip-example <city-pack> <ip> <method-id> [--zone <IANA-name>] [--local] [--flat]";

fn named_zone(name: &str) -> Result<TimeZone> {
    let tz = TimeZone::get(name)?;
    if tz.is_unknown() || tz.iana_name().is_none() {
        return Err("expected a recognized IANA time-zone name".into());
    }
    Ok(tz)
}

fn select_zone(
    explicit: Option<&str>,
    from_pack: Option<&str>,
    local: bool,
    device_zone: impl FnOnce() -> Result<TimeZone>,
) -> Result<TimeZone> {
    if let Some(name) = explicit {
        return named_zone(name);
    }
    if let Some(zone) = from_pack.and_then(|name| named_zone(name).ok()) {
        return Ok(zone);
    }
    if local {
        let zone = device_zone().map_err(|err| {
            format!("device time zone unavailable ({err}); supply --zone with an IANA name")
        })?;
        if !zone.is_unknown() && zone.iana_name().is_some() {
            return Ok(zone);
        }
    }
    Err("no usable time zone for this IP; supply --zone with an IANA name".into())
}

fn schedule(
    location: Option<GeoFixWithZone>,
    explicit: Option<&str>,
    local: bool,
    method: Method,
    now: Timestamp,
) -> Result<(TimeZone, PrayerTimes)> {
    let location = location.ok_or(
        "no city coordinates for this IP; use PrayerTimes::compute with known coordinates and an IANA zone",
    )?;
    let zone = select_zone(explicit, location.time_zone.as_deref(), local, || {
        Ok(TimeZone::try_system()?)
    })?;
    let point = location.fix.point;
    let coords = Coordinates::new(point.latitude, point.longitude)?;
    let date = now.to_zoned_datetime(zone.clone()).date();
    let times = PrayerTimes::compute(date, &coords, &zone, &Params::new(method))?;
    Ok((zone, times))
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let pack = args.next().ok_or(USAGE)?;
    let ip: IpAddr = args.next().ok_or(USAGE)?.parse()?;
    let method = Method::from_id(&args.next().ok_or(USAGE)?).ok_or("unknown method ID")?;
    let mut explicit = None;
    let mut local = false;
    let mut flat = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--zone" if explicit.is_none() => explicit = Some(args.next().ok_or(USAGE)?),
            "--local" if !local => local = true,
            "--flat" if !flat => flat = true,
            _ => return Err(USAGE.into()),
        }
    }
    let resolver = if flat {
        GeoIpResolver::from_flat_packed_file(pack)?
    } else {
        GeoIpResolver::from_paged_packed_file(pack)?
    };
    let location = resolver.lookup_ip_with_zone(ip)?;
    let (zone, times) = schedule(
        location,
        explicit.as_deref(),
        local,
        method,
        Timestamp::now(),
    )?;
    println!(
        "{} | {} | {}",
        times.date(),
        zone.iana_name().unwrap_or("unknown"),
        method.id()
    );
    for prayer in [
        Prayer::Fajr,
        Prayer::Sunrise,
        Prayer::Dhuhr,
        Prayer::Asr,
        Prayer::Maghrib,
        Prayer::Isha,
    ] {
        match times.get(prayer) {
            Some(time) => println!("{prayer:?} {}", time.strftime("%H:%M %:z")),
            None => println!("{prayer:?} unavailable ({:?})", times.status(prayer)),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
