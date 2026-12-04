use rs_geoip::ip_city_pack::{
    PACKED_IP_CITY_DB_VERSION, PackedCityRecord, PackedIpCityDb, PackedRangeRecord,
    PagedPackedIpCityDb,
};
use std::{fs, io::Write, process::Command};

#[test]
fn calendar_selection_and_midnight_are_visible_in_cli_output() {
    let db = PackedIpCityDb {
        version: PACKED_IP_CITY_DB_VERSION,
        city_count: 2,
        range_count: 2,
        cities: vec![
            PackedCityRecord {
                city_name: "Makkah".into(),
                country_code: "SA".into(),
                latitude: 21.4225,
                longitude: 39.8262,
            },
            PackedCityRecord {
                city_name: "Iceland".into(),
                country_code: "IS".into(),
                latitude: 65.1,
                longitude: -24.0,
            },
        ],
        ranges: (0..2)
            .map(|i| PackedRangeRecord {
                ip_range_start: i + 1,
                ip_range_end: i + 1,
                city_id: i,
            })
            .collect(),
    };
    let bytes = PagedPackedIpCityDb::from_flat(&db, 1)
        .unwrap()
        .encode_bytes()
        .unwrap();
    let path = std::env::temp_dir().join(format!("salah-cli-{}.bin", std::process::id()));
    fs::File::create_new(&path)
        .unwrap()
        .write_all(&bytes)
        .unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_rs-salah-geoip-example"))
            .arg(&path)
            .args(args)
            .output()
            .unwrap()
    };
    let makkah = [
        "::ffff:0.0.0.1",
        "makkah",
        "--zone",
        "Asia/Riyadh",
        "--at",
        "2026-03-01T12:00:00Z",
    ];
    let iceland = [
        "0.0.0.2",
        "mwl",
        "--zone",
        "Atlantic/Reykjavik",
        "--at",
        "2026-06-22T00:00:01Z",
    ];
    let regular = run(&makkah);
    let adjusted = run(&[&makkah[..], &["--ramadan-isha"]].concat());
    let missing = run(&[&iceland[..], &["--hijri"]].concat());
    let late = run(&[&iceland[..], &["--authority", "tabular"]].concat());
    fs::remove_file(path).unwrap();

    assert!(regular.status.success());
    assert!(String::from_utf8_lossy(&regular.stderr).contains("--ramadan-isha"));
    assert!(String::from_utf8_lossy(&regular.stdout).contains("Isha 19:56"));
    assert!(adjusted.status.success());
    let out = String::from_utf8_lossy(&adjusted.stdout);
    assert!(
        out.contains("Isha 20:26") && out.contains("Based on SA month start"),
        "{out}"
    );
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stdout).contains("Maghrib 2026-06-23"));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("no Hijri records"));
    assert!(late.status.success());
    let out = String::from_utf8_lossy(&late.stdout);
    assert!(
        out.contains("Current Hijri date (corresponding daytime)  2026-06-21"),
        "{out}"
    );
    assert!(out.contains("Isha 2026-06-23"));
}
