use super::*;
use jiff::civil::date;
use rs_geoip::ip_city_pack::{
    CityTimeZones, Ipv6CityRange, PACKED_IP_CITY_DB_VERSION, PackedCityRecord, PackedIpCityDb,
    PackedRangeRecord, PagedPackedIpCityDb,
};
use rs_salah::hijri::Eid;
use std::net::Ipv4Addr;

fn fixture(with_zones: bool) -> Result<GeoIpResolver> {
    let rows = [
        ("Dubai", "AE", 25.2048, 55.2708, "Asia/Dubai"),
        ("New York", "US", 40.7128, -74.0060, "America/New_York"),
        (
            "Los Angeles",
            "US",
            34.0522,
            -118.2437,
            "America/Los_Angeles",
        ),
    ];
    let mut cities = Vec::new();
    let mut ranges = Vec::new();
    for (i, &(city, country, latitude, longitude, _)) in rows.iter().enumerate() {
        cities.push(PackedCityRecord {
            city_name: city.into(),
            country_code: country.into(),
            latitude,
            longitude,
        });
        let ip = u32::from(Ipv4Addr::new(192, 0, 2, i as u8 + 1));
        ranges.push(PackedRangeRecord {
            ip_range_start: ip,
            ip_range_end: ip,
            city_id: i as u32,
        });
    }
    let db = PackedIpCityDb {
        version: PACKED_IP_CITY_DB_VERSION,
        city_count: cities.len() as u32,
        range_count: ranges.len() as u32,
        cities,
        ranges,
    };
    let paged = PagedPackedIpCityDb::from_flat(&db, 1)?;
    let bytes = if with_zones {
        let names = CityTimeZones::from_city_names(rows.iter().map(|r| Some(r.4)))?;
        let v6 = [Ipv6CityRange::new(
            "2001:db8::1".parse()?,
            "2001:db8::ff".parse()?,
            0,
        )];
        paged.encode_bytes_with_ipv6(&names, &v6)?
    } else {
        paged.encode_bytes()?
    };
    Ok(GeoIpResolver::from_paged_packed_bytes(&bytes)?)
}

#[test]
fn dubai_schedule_uses_tomorrow_at_utc_evening() -> Result<()> {
    let fix = fixture(true)?.lookup_ip_with_zone([192, 0, 2, 1].into())?;
    let Schedule {
        zone,
        times: prayers,
        ..
    } = schedule(
        fix,
        None,
        false,
        Method::Mwl,
        "2026-12-01T21:00:00Z".parse()?,
    )?;
    assert_eq!(zone.iana_name(), Some("Asia/Dubai"));
    assert_eq!(prayers.date(), date(2026, 12, 2));
    Ok(())
}

#[test]
fn ipv4_and_ipv6_for_the_same_city_produce_the_same_prayers() -> Result<()> {
    let resolver = fixture(true)?;
    let now = "2026-12-01T21:00:00Z".parse()?;
    let v4 = resolver.lookup_ip_with_zone("192.0.2.1".parse()?)?;
    let v6 = resolver.lookup_ip_with_zone("2001:db8::42".parse()?)?;
    let Schedule {
        zone: zone4,
        times: times4,
        ..
    } = schedule(v4, None, false, Method::Mwl, now)?;
    let Schedule {
        zone: zone6,
        times: times6,
        ..
    } = schedule(v6, None, false, Method::Mwl, now)?;
    assert_eq!(zone4.iana_name(), Some("Asia/Dubai"));
    assert_eq!(zone4.iana_name(), zone6.iana_name());
    assert_eq!(times4, times6);
    Ok(())
}

#[test]
fn new_york_prayers_follow_both_dst_changes() -> Result<()> {
    let fix = fixture(true)?.lookup_ip_with_zone([192, 0, 2, 2].into())?;
    for (instant, offset) in [
        ("2026-03-07T16:00:00Z", "-05:00"),
        ("2026-03-08T16:00:00Z", "-04:00"),
        ("2026-10-31T16:00:00Z", "-04:00"),
        ("2026-11-01T16:00:00Z", "-05:00"),
    ] {
        let Schedule { times: prayers, .. } =
            schedule(fix.clone(), None, false, Method::Mwl, instant.parse()?)?;
        let dhuhr = prayers.get(Prayer::Dhuhr).ok_or("expected Dhuhr")?;
        assert_eq!(dhuhr.strftime("%:z").to_string(), offset);
    }
    Ok(())
}

#[test]
fn same_country_can_have_two_prayer_dates_at_one_instant() -> Result<()> {
    let resolver = fixture(true)?;
    let now = "2026-07-02T06:00:00Z".parse()?;
    for (octet, zone, local_date) in [
        (2, "America/New_York", date(2026, 7, 2)),
        (3, "America/Los_Angeles", date(2026, 7, 1)),
    ] {
        let fix = resolver.lookup_ip_with_zone([192, 0, 2, octet].into())?;
        let Schedule {
            zone: resolved,
            times: prayers,
            ..
        } = schedule(fix, None, false, Method::Mwl, now)?;
        assert_eq!(resolved.iana_name(), Some(zone));
        assert_eq!(prayers.date(), local_date);
    }
    Ok(())
}

#[test]
fn override_then_pack_then_opt_in_device() -> Result<()> {
    let never = || -> Result<TimeZone> { panic!("unexpected device lookup") };
    let explicit = select_zone(Some("Asia/Tokyo"), Some("Europe/London"), true, never)?;
    assert_eq!(explicit.iana_name(), Some("Asia/Tokyo"));
    assert!(select_zone(Some("Invalid/Zone"), Some("Europe/London"), true, never).is_err());
    assert_eq!(
        select_zone(None, Some("Europe/London"), true, never)?.iana_name(),
        Some("Europe/London")
    );
    assert!(
        select_zone(None, None, true, || Err("unavailable".into()))
            .is_err_and(|err| err.to_string().contains("--zone"))
    );
    for invalid in [
        None,
        Some("Invalid/Zone"),
        Some("Etc/Unknown"),
        Some("+04:00"),
    ] {
        assert!(select_zone(None, invalid, false, never).is_err());
        assert_eq!(
            select_zone(None, invalid, true, || named_zone("Asia/Dubai"))?.iana_name(),
            Some("Asia/Dubai")
        );
    }
    Ok(())
}

#[test]
fn legacy_pack_needs_zone_and_ipv6_needs_coordinates() -> Result<()> {
    let resolver = fixture(false)?;
    let now = "2026-12-01T21:00:00Z".parse()?;
    let fix = resolver.lookup_ip_with_zone([192, 0, 2, 1].into())?;
    assert!(
        schedule(fix.clone(), None, false, Method::Mwl, now)
            .is_err_and(|err| err.to_string().contains("--zone"))
    );
    assert_eq!(
        schedule(fix, Some("Asia/Dubai"), false, Method::Mwl, now)?
            .times
            .date(),
        date(2026, 12, 2)
    );
    let missing = resolver.lookup_ip_with_zone("2001:db8::1".parse()?)?;
    assert!(
        schedule(missing, Some("Asia/Dubai"), false, Method::Mwl, now)
            .is_err_and(|err| err.to_string().contains("coordinates"))
    );
    Ok(())
}

#[test]
fn dubai_both_address_families_roll_into_eid_at_local_sunset() -> Result<()> {
    let resolver = fixture(true)?;
    let morning = "2026-03-19T08:00:00Z".parse()?;
    let evening = "2026-03-19T16:00:00Z".parse()?;
    for ip in ["192.0.2.1", "2001:db8::42"] {
        let s = schedule(
            resolver.lookup_ip_with_zone(ip.parse()?)?,
            None,
            false,
            Method::Mwl,
            evening,
        )?;
        let (id, cal) = s.calendar(None, None)?;
        assert_eq!(id, "AE");
        let day = cal.at(morning, &s.coords, &s.zone)?;
        assert_eq!(day, cal.on(s.times.date())?);
        assert!(day.is_ramadan());
        let night = cal.at(evening, &s.coords, &s.zone)?;
        assert_eq!(night.eid(), Some(Eid::Fitr));
        assert_eq!(night.gregorian, date(2026, 3, 20));
        assert_eq!(cal.announced_eid(1447, Eid::Fitr)?, Some(night));
    }
    Ok(())
}

#[test]
fn authority_override_is_independent_of_location_and_zone() -> Result<()> {
    let fix = fixture(true)?.lookup_ip_with_zone("192.0.2.1".parse()?)?;
    let now = "2026-03-19T16:00:00Z".parse()?;
    let s = schedule(fix, Some("Asia/Dubai"), false, Method::Mwl, now)?;
    let (id, cal) = s.calendar(Some("sg"), None)?;
    assert_eq!(id, "SG");
    assert!(cal.at(now, &s.coords, &s.zone)?.is_ramadan());
    assert_eq!(cal.eid(1447, Eid::Fitr)?.gregorian, date(2026, 3, 21));
    assert_eq!(s.zone.iana_name(), Some("Asia/Dubai"));
    Ok(())
}

#[test]
fn no_implicit_country_or_tabular_fallback() -> Result<()> {
    let fix = fixture(true)?.lookup_ip_with_zone("192.0.2.2".parse()?)?;
    let mut s = schedule(
        fix,
        Some("Asia/Dubai"),
        false,
        Method::Mwl,
        "2026-03-19T16:00:00Z".parse()?,
    )?;
    for country in [Some("ZZ"), Some("tabular"), Some("US-CHC"), None] {
        s.country = country.map(str::to_owned);
        assert!(s.calendar(None, None).is_err());
        assert!(s.calendar(Some("AE"), None).is_ok());
    }
    let (_, cal) = s.calendar(Some("tabular"), None)?;
    assert!(cal.announced_eid(1447, Eid::Fitr)?.is_none());
    let file = calendar::Input::File("ignored.tsv".into());
    assert!(s.calendar(Some("tabular"), Some(&file)).is_err());
    let live = calendar::Input::Live("unused".into());
    assert!(s.calendar(Some("tabular"), Some(&live)).is_err());
    #[cfg(not(feature = "hijri-live"))]
    assert!(s.calendar(Some("AE"), Some(&live)).is_err());
    let missing = calendar::Input::File("nonexistent-calendar.tsv".into());
    assert!(s.calendar(Some("AE"), Some(&missing)).is_err());
    Ok(())
}

#[test]
fn supplied_snapshot_replaces_bundled_country_decision() -> Result<()> {
    use std::io::Write;
    let fix = fixture(true)?.lookup_ip_with_zone("192.0.2.1".parse()?)?;
    let s = schedule(
        fix,
        None,
        false,
        Method::Mwl,
        "2026-03-19T16:00:00Z".parse()?,
    )?;
    let path = std::env::temp_dir().join(format!("rs-salah-calendar-{}.tsv", std::process::id()));
    let mut file = std::fs::File::create_new(&path)?;
    writeln!(
        file,
        "AE\t1447\t10\t2026-03-21\tdecision\thttps://example.org/fixture"
    )?;
    drop(file);
    let input = calendar::Input::File(path.to_str().ok_or("non-UTF8 temp path")?.to_owned());
    let result = s.calendar(None, Some(&input));
    std::fs::remove_file(&path)?;
    let (_, cal) = result?;
    assert_eq!(cal.eid(1447, Eid::Fitr)?.gregorian, date(2026, 3, 21));
    Ok(())
}

#[test]
fn mawlid_option_is_explicit_and_independent_of_the_country() -> Result<()> {
    assert_eq!(calendar::mawlid(None)?, Some(MawlidDate::Twelfth));
    assert_eq!(calendar::mawlid(Some("12"))?, Some(MawlidDate::Twelfth));
    assert_eq!(calendar::mawlid(Some("17"))?, Some(MawlidDate::Seventeenth));
    assert_eq!(calendar::mawlid(Some("off"))?, None);
    assert!(calendar::mawlid(Some("13")).is_err());
    let resolver = fixture(true)?;
    let now = "2026-08-24T16:00:00Z".parse()?;
    for ip in ["192.0.2.1", "2001:db8::42"] {
        let s = schedule(
            resolver.lookup_ip_with_zone(ip.parse()?)?,
            None,
            false,
            Method::Mwl,
            now,
        )?;
        let (_, cal) = s.calendar(None, None)?;
        let current = cal.at(now, &s.coords, &s.zone)?;
        assert_eq!(
            current.observance(calendar::mawlid(None)?),
            Some(rs_salah::hijri::Observance::Mawlid(MawlidDate::Twelfth))
        );
        assert_eq!(current.observance(calendar::mawlid(Some("17"))?), None);
    }
    Ok(())
}

#[test]
fn geoip_lists_scoped_choices_without_selecting_a_community() -> Result<()> {
    let fix = fixture(true)?.lookup_ip_with_zone("192.0.2.1".parse()?)?;
    let mut s = schedule(
        fix,
        None,
        false,
        Method::Mwl,
        "2026-03-19T16:00:00Z".parse()?,
    )?;
    for (country, id) in [
        ("LB", "LB-DAR"),
        ("IQ", "IQ-SUNNI"),
        ("LY", "LY-COUNCIL"),
        ("YE", "YE-ADEN"),
    ] {
        s.country = Some(country.into());
        let message = s
            .calendar(None, None)
            .err()
            .ok_or("implicit choice")?
            .to_string();
        assert!(message.contains(id) && message.contains("--authority"));
        assert_eq!(s.calendar(Some(id), None)?.0, id);
    }
    s.country = Some("KW".into());
    assert_eq!(s.calendar(None, None)?.0, "KW");
    Ok(())
}

// Synthetic rectangles only. Rebuild with
// boundaries import-geojson countries.geojson countries.cbx 60 code
#[test]
fn checked_dual_stack_keeps_the_same_prayers_clock_and_explicit_authority() -> Result<()> {
    let map = Boundaries::from_bytes(include_bytes!("countries.cbx"))?;
    let resolver = fixture(true)?;
    let now = "2026-03-19T16:00:00Z".parse()?;
    for ip in ["192.0.2.1", "2001:db8::42"] {
        let mut s = schedule(
            resolver.lookup_ip_with_zone(ip.parse()?)?,
            None,
            false,
            Method::Mwl,
            now,
        )?;
        let before = s.times.get(Prayer::Maghrib).cloned();
        s.verify_country(&map)?;
        let check = s.check.as_ref().ok_or("missing check")?;
        assert_eq!(check.status, CountryStatus::Agreement);
        assert!(check.ids.iter().any(|id| id == "AE-DU"));
        assert_eq!(s.calendar(None, None)?.0, "AE");
        assert_eq!(s.calendar(Some("SG"), None)?.0, "SG");
        assert_eq!(s.zone.iana_name(), Some("Asia/Dubai"));
        assert_eq!(s.times.get(Prayer::Maghrib).cloned(), before);
    }
    Ok(())
}

#[test]
fn verification_never_guesses_an_authority_on_ambiguous_or_missing_evidence() -> Result<()> {
    let map = Boundaries::from_bytes(include_bytes!("countries.cbx"))?;
    let resolver = fixture(true)?;
    for (lat, lon, provider, status) in [
        (42., -6., Some("AE"), CountryStatus::Conflict),
        (0., 0., Some("AE"), CountryStatus::NoLandMatch),
        (32., 35., Some("PS"), CountryStatus::PolicyReview),
        (48., 2., Some("FR"), CountryStatus::Agreement), // two countries overlap
        (25., 55., None, CountryStatus::NoProvider),
        (25., 55., Some("SG"), CountryStatus::OutsideCoverage),
        (10., 5., Some("AE"), CountryStatus::Conflict), // subdivision only
    ] {
        let mut fix = resolver
            .lookup_ip_with_zone("192.0.2.1".parse()?)?
            .ok_or("fixture")?;
        fix.fix.point.latitude = lat;
        fix.fix.point.longitude = lon;
        fix.fix.country_code = provider.map(str::to_owned);
        let mut s = schedule(
            Some(fix),
            Some("Asia/Dubai"),
            false,
            Method::Mwl,
            "2026-03-19T16:00:00Z".parse()?,
        )?;
        s.verify_country(&map)?;
        let check = s.check.as_ref().ok_or("missing evidence")?;
        assert_eq!(check.status, status);
        assert_eq!(check.verified, None);
        assert_eq!(s.country.as_deref(), provider);
        assert!(
            s.calendar(None, None)
                .is_err_and(|e| e.to_string().contains("--authority"))
        );
        assert_eq!(s.calendar(Some("AE"), None)?.0, "AE");
        assert_eq!(s.calendar(Some("tabular"), None)?.0, "tabular");
    }
    Ok(())
}

#[test]
fn mapped_clients_keep_the_same_clock_and_country() -> Result<()> {
    let resolver = fixture(true)?;
    let v4 = resolver
        .lookup_ip_with_zone("192.0.2.1".parse()?)?
        .ok_or("missing city")?;
    assert_eq!(
        resolver.lookup_ip_with_zone("::ffff:192.0.2.1".parse()?)?,
        Some(v4)
    );
    Ok(())
}

#[test]
fn ramadan_isha_follows_the_selected_evening_and_both_transitions() -> Result<()> {
    let mut fix = fixture(true)?
        .lookup_ip_with_zone("192.0.2.1".parse()?)?
        .ok_or("missing city")?;
    fix.fix.point.latitude = 21.4225;
    fix.fix.point.longitude = 39.8262;
    fix.fix.country_code = Some("SA".into());
    fix.time_zone = Some("Asia/Riyadh".into());
    for (instant, authority, active) in [
        ("2026-02-16T12:00:00Z", None, false),
        ("2026-02-17T12:00:00Z", None, true),
        ("2026-02-17T12:00:00Z", Some("BD"), false),
        ("2026-03-01T12:00:00Z", None, true),
        ("2026-03-18T12:00:00Z", None, true),
        ("2026-03-19T12:00:00Z", None, false),
    ] {
        let method = Method::UmmAlQura;
        let mut s = schedule(Some(fix.clone()), None, false, method, instant.parse()?)?;
        let before = s.times.get(Prayer::Isha).ok_or("missing Isha")?.timestamp();
        let (_, cal) = s.calendar(authority, None)?;
        let evening = s.apply_evening_rule(method, &cal)?;
        assert_eq!(evening.is_ramadan(), active, "{instant} {authority:?}");
        let after = s.times.get(Prayer::Isha).ok_or("missing Isha")?.timestamp();
        assert_eq!(
            after.as_second() - before.as_second(),
            if active { 1800 } else { 0 }
        );
        if instant.starts_with("2026-03-01") {
            assert_eq!(after, "2026-03-01T20:26:00+03:00".parse::<Timestamp>()?);
        }
        assert!(s.apply_evening_rule(Method::Mwl, &cal).is_err());
    }
    Ok(())
}

#[test]
fn late_sunset_retains_the_prior_day_and_labels_next_day_prayers() -> Result<()> {
    let coords = Coordinates::new(65.1, -24.)?;
    let tz = named_zone("Atlantic/Reykjavik")?;
    let day = date(2026, 6, 22);
    let times = PrayerTimes::compute(day, &coords, &tz, &Params::new(Method::Mwl))?;
    let cal = HijriCalendar::tabular();
    let before = cal.at("2026-06-22T00:00:01Z".parse()?, &coords, &tz)?;
    let after = cal.at("2026-06-22T01:30:00Z".parse()?, &coords, &tz)?;
    assert_eq!(before.gregorian, day.yesterday()?);
    assert_eq!(after.gregorian, day);
    for prayer in [Prayer::Maghrib, Prayer::Isha] {
        let clock = prayer_clock(day, times.get(prayer).ok_or("missing late prayer")?);
        assert!(clock.starts_with("2026-06-23 "), "{clock}");
    }
    assert!(!prayer_clock(day, times.get(Prayer::Dhuhr).ok_or("missing Dhuhr")?).contains("2026-"));
    Ok(())
}
