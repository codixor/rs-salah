use super::*;
use jiff::civil::date;
use rs_geoip::ip_city_pack::{
    CityTimeZones, Ipv6CityRange, PACKED_IP_CITY_DB_VERSION, PackedCityRecord, PackedIpCityDb,
    PackedRangeRecord, PagedPackedIpCityDb,
};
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
    let (zone, prayers) = schedule(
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
    let (zone4, times4) = schedule(v4, None, false, Method::Mwl, now)?;
    let (zone6, times6) = schedule(v6, None, false, Method::Mwl, now)?;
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
        let (_, prayers) = schedule(fix.clone(), None, false, Method::Mwl, instant.parse()?)?;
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
        let (resolved, prayers) = schedule(fix, None, false, Method::Mwl, now)?;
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
            .unwrap_err()
            .to_string()
            .contains("--zone")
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
            .unwrap_err()
            .to_string()
            .contains("--zone")
    );
    assert_eq!(
        schedule(fix, Some("Asia/Dubai"), false, Method::Mwl, now)?
            .1
            .date(),
        date(2026, 12, 2)
    );
    let missing = resolver.lookup_ip_with_zone("2001:db8::1".parse()?)?;
    assert!(
        schedule(missing, Some("Asia/Dubai"), false, Method::Mwl, now)
            .unwrap_err()
            .to_string()
            .contains("coordinates")
    );
    Ok(())
}
