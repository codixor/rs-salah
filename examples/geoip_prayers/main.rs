//! Resolve local prayers and optional sunset-aware Hijri dates from a city pack.
#![forbid(unsafe_code)]

#[path = "../common/calendar.rs"]
mod calendar;
use jiff::{Timestamp, tz::TimeZone};
use rs_boundaries::{Boundaries, CountryPolicy, CountryStatus};
use rs_geoip::{GeoFixWithZone, GeoIpResolver};
use rs_salah::hijri::{HijriCalendar, MawlidDate};
use rs_salah::{Coordinates, IshaRule, Method, Params, Prayer, PrayerTimes};
use std::{env, error::Error, net::IpAddr};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const USAGE: &str = "usage: rs-salah-geoip-example <city-pack> <ip> <method-id> [--boundaries <pack.bin>] [--zone <IANA-name>] [--local] [--flat] [--at <RFC3339>] [--hijri] [--ramadan-isha] [--authority <id|tabular>] [--calendar <snapshot.tsv|snapshot.bin> | --live-calendar DIR] [--mawlid 12|17|off]";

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

struct CountryCheck {
    status: CountryStatus,
    ids: Vec<String>,
    verified: Option<String>,
}

struct Schedule {
    zone: TimeZone,
    times: PrayerTimes,
    coords: Coordinates,
    country: Option<String>,
    check: Option<CountryCheck>,
}

impl Schedule {
    fn verify_country(&mut self, map: &Boundaries) -> Result<()> {
        let e = map.assess(
            self.coords.latitude(),
            self.coords.longitude(),
            self.country.as_deref(),
        )?;
        self.check = Some(CountryCheck {
            status: e.status,
            verified: e.select(CountryPolicy::RequireAgreement).map(str::to_owned),
            ids: e.ids.into_iter().map(str::to_owned).collect(),
        });
        Ok(())
    }

    fn calendar(
        &self,
        authority: Option<&str>,
        path: Option<&calendar::Input>,
    ) -> Result<(String, HijriCalendar)> {
        let id=match (authority,self.check.as_ref()){
            (Some(id),_)=>id,
            (None,Some(check))=>check.verified.as_deref().ok_or(
                "country verification requires a unique matching country. Supply --authority or --authority tabular"
            )?,
            (None,None)=>self.country.as_deref()
                .filter(|code|code.len()==2 && code.bytes().all(|b|b.is_ascii_alphabetic()))
                .ok_or("no usable GeoIP country. Supply --authority or --authority tabular")?,
        };
        let id = if id.eq_ignore_ascii_case("tabular") {
            "tabular".to_owned()
        } else {
            id.to_ascii_uppercase()
        };
        let calendar = calendar::load(&id, path)?;
        Ok((id, calendar))
    }

    fn apply_evening_rule<'a>(
        &mut self,
        method: Method,
        calendar: &'a HijriCalendar,
    ) -> Result<rs_salah::hijri::HijriDate<'a>> {
        let date = self.times.date();
        let evening = calendar.evening_in(date, &self.zone)?;
        let mut params = Params::new(method);
        if !has_ramadan_interval(method) {
            return Err("--ramadan-isha requires a method with a Ramadan interval (makkah)".into());
        }
        params.ramadan = evening.is_ramadan();
        self.times = PrayerTimes::compute(date, &self.coords, &self.zone, &params)?;
        Ok(evening)
    }

    fn show_hijri(
        &self,
        now: Timestamp,
        id: &str,
        calendar: &HijriCalendar,
        explicit: bool,
        mawlid: Option<MawlidDate>,
    ) -> Result<()> {
        let current = calendar.at(now, &self.coords, &self.zone)?;
        let daytime = calendar.on(self.times.date())?;
        let selection = if explicit {
            "explicit"
        } else if self.check.is_some() {
            "GeoIP and boundary country suggestion"
        } else {
            "GeoIP country suggestion"
        };
        println!("Hijri calendar {id} ({selection})");
        calendar::show("Local daytime", daytime);
        println!("Ramadan daytime  {}", daytime.is_ramadan());
        if current.gregorian != daytime.gregorian {
            calendar::show("Current Hijri date (corresponding daytime)", current);
        }
        calendar::show_year(calendar, current, mawlid)
    }
}

fn schedule(
    location: Option<GeoFixWithZone>,
    explicit: Option<&str>,
    local: bool,
    method: Method,
    now: Timestamp,
) -> Result<Schedule> {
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
    Ok(Schedule {
        zone,
        times,
        coords,
        country: location.fix.country_code,
        check: None,
    })
}

fn has_ramadan_interval(method: Method) -> bool {
    matches!(
        Params::new(method).method.isha,
        IshaRule::Interval {
            ramadan_minutes: Some(_),
            ..
        }
    )
}

fn prayer_clock(date: jiff::civil::Date, time: &jiff::ZonedDateTime) -> String {
    if time.date() == date {
        time.strftime("%H:%M %:z").to_string()
    } else {
        time.strftime("%Y-%m-%d %H:%M %:z").to_string()
    }
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let pack = args.next().ok_or(USAGE)?;
    let ip: IpAddr = args.next().ok_or(USAGE)?.parse()?;
    let method = Method::from_id(&args.next().ok_or(USAGE)?).ok_or("unknown method ID")?;
    let mut explicit = None;
    let mut local = false;
    let mut flat = false;
    let mut boundaries = None;
    let mut hijri = false;
    let mut ramadan_isha = false;
    let mut authority = None;
    let mut calendar = None;
    let mut at = None;
    let mut mawlid = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--hijri" if !hijri => hijri = true,
            "--ramadan-isha" if !ramadan_isha => ramadan_isha = true,
            "--authority" if authority.is_none() => authority = Some(args.next().ok_or(USAGE)?),
            "--calendar" if calendar.is_none() => {
                calendar = Some(calendar::Input::File(args.next().ok_or(USAGE)?))
            }
            "--live-calendar" if calendar.is_none() => {
                calendar = Some(calendar::Input::Live(args.next().ok_or(USAGE)?))
            }
            "--mawlid" if mawlid.is_none() => mawlid = Some(args.next().ok_or(USAGE)?),
            "--at" if at.is_none() => at = Some(args.next().ok_or(USAGE)?.parse::<Timestamp>()?),
            "--zone" if explicit.is_none() => explicit = Some(args.next().ok_or(USAGE)?),
            "--local" if !local => local = true,
            "--flat" if !flat => flat = true,
            "--boundaries" if boundaries.is_none() => boundaries = Some(args.next().ok_or(USAGE)?),
            _ => return Err(USAGE.into()),
        }
    }
    let show_hijri =
        ramadan_isha || hijri || authority.is_some() || calendar.is_some() || mawlid.is_some();
    let mawlid = calendar::mawlid(mawlid.as_deref())?;
    let resolver = if flat {
        GeoIpResolver::from_flat_packed_file(pack)?
    } else {
        GeoIpResolver::from_paged_packed_file(pack)?
    };
    let location = resolver.lookup_ip_with_zone(ip)?;
    let now = at.unwrap_or_else(Timestamp::now);
    let mut schedule = schedule(location, explicit.as_deref(), local, method, now)?;
    if let Some(path) = boundaries {
        schedule.verify_country(&Boundaries::open(path)?)?;
        if let Some(check) = &schedule.check {
            println!(
                "Country status={} provider={:?} ids={:?} verified={:?}",
                check.status.as_str(),
                schedule.country,
                check.ids,
                check.verified
            );
        }
    }
    // Only the evening adjustment needs a calendar before printing prayers.
    let mut selected = None;
    if ramadan_isha {
        let (id, cal) = schedule.calendar(authority.as_deref(), calendar.as_ref())?;
        let evening = schedule.apply_evening_rule(method, &cal)?;
        println!(
            "Isha uses {id} at sunset. Ramadan interval active = {}",
            evening.is_ramadan()
        );
        calendar::show("Evening basis (corresponding daytime)", evening);
        selected = Some((id, cal));
    } else if has_ramadan_interval(method) {
        eprintln!(
            "Using the regular Isha interval. Pass --ramadan-isha and choose your Hijri authority for the evening adjustment."
        );
    }
    let Schedule { zone, times, .. } = &schedule;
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
            Some(time) => println!("{prayer:?} {}", prayer_clock(times.date(), time)),
            None => println!("{prayer:?} unavailable ({:?})", times.status(prayer)),
        }
    }
    if show_hijri {
        let (id, cal) = match selected {
            Some(selected) => selected,
            None => schedule.calendar(authority.as_deref(), calendar.as_ref())?,
        };
        schedule.show_hijri(now, &id, &cal, authority.is_some(), mawlid)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
