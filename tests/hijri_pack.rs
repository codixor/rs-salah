#![cfg(feature = "hijri-pack")]
#![allow(clippy::unwrap_used)]
use rs_salah::hijri::{ANNOUNCEMENTS, CalendarError, HijriCalendar, pack};
use std::collections::BTreeSet;

const ROW: &str = "ae\t1447\t10\t2026-03-20\tdecision\thttps://example.org/1";
const NEXT: &str = "ae\t1447\t11\t2026-04-19\tcalendar\thttps://example.org/2";

#[test]
fn matches_every_authority_month_day_and_evidence() {
    let bin = pack::encode(ANNOUNCEMENTS).unwrap();
    let years: BTreeSet<_> = ANNOUNCEMENTS
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .map(|s| {
            let mut fields = s.split('\t');
            (
                fields.next().unwrap(),
                fields.next().unwrap().parse::<i16>().unwrap(),
            )
        })
        .collect();
    assert!(!years.is_empty());
    for (id, year) in years {
        let a = HijriCalendar::bundled(id).unwrap();
        let b = HijriCalendar::from_snapshot(&id.to_ascii_lowercase(), &bin).unwrap();
        for m in 1..=12 {
            for d in 1..=30 {
                assert_eq!(
                    a.gregorian(year, m, d),
                    b.gregorian(year, m, d),
                    "{id} {year}-{m}-{d}"
                );
            }
        }
    }
    assert!(matches!(
        HijriCalendar::from_pack("missing", &bin),
        Err(CalendarError::UnknownAuthority)
    ));
}

#[test]
fn canonical_order_and_whole_snapshot_validation() {
    let a = pack::encode(&format!("{ROW}\n{NEXT}")).unwrap();
    let b = pack::encode(&format!("# note\r\n{NEXT}\r\n{ROW}\r\n")).unwrap();
    assert_eq!(a, b);
    assert!(pack::encode("# empty").is_err());
    assert!(pack::encode(&format!("{ROW}\n{ROW}")).is_err());
    assert!(pack::encode(&format!("{ROW}\n{}", NEXT.replace("04-19", "04-22"))).is_err());
    assert_eq!(
        HijriCalendar::from_snapshot("ae", ROW.as_bytes())
            .unwrap()
            .gregorian(1447, 10, 1),
        HijriCalendar::from_pack("ae", &pack::encode(ROW).unwrap())
            .unwrap()
            .gregorian(1447, 10, 1)
    );
}

#[test]
fn rejects_truncation_excess_unknown_version_and_corruption() {
    let mut bin = pack::encode(ROW).unwrap();
    for n in 0..bin.len() {
        assert!(HijriCalendar::from_pack("ae", &bin[..n]).is_err());
    }
    for n in [5, 8, 12, 16, bin.len() - 1] {
        bin[n] ^= 0x80;
        assert!(HijriCalendar::from_pack("ae", &bin).is_err());
        bin[n] ^= 0x80;
    }
    bin.push(0);
    assert!(HijriCalendar::from_pack("ae", &bin).is_err());
    bin[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(HijriCalendar::from_pack("ae", &bin).is_err());
}

// One literal-only LZ4 sequence, independent of the production encoder.
fn frame(raw: &[u8]) -> Vec<u8> {
    let mut bin = b"RSHJ\0\x01\0\0".to_vec();
    bin.extend((raw.len() as u32).to_le_bytes());
    bin.extend((raw.len() as u32 + 2).to_le_bytes());
    bin.extend(crc32fast::hash(raw).to_le_bytes());
    bin.extend([0xf0, (raw.len() - 15) as u8]);
    bin.extend(raw);
    bin
}
fn bad_day(day: i32) -> Vec<u8> {
    let raw = b"\x02\0AE\0\0\0\0\0\0\0\0\x01\x09\0https://a";
    let mut other = raw.to_vec();
    other[2..4].copy_from_slice(b"XX");
    other[8..12].copy_from_slice(&day.to_le_bytes());
    frame(&[raw.as_slice(), &other].concat())
}

#[test]
fn rejects_extreme_days_even_in_unselected_records() {
    for day in [
        i32::MIN,
        -7_304_485,
        -7_304_484,
        7_304_484,
        7_304_485,
        i32::MAX,
    ] {
        let bytes = bad_day(day);
        for result in [
            HijriCalendar::from_pack("AE", &bytes),
            HijriCalendar::from_snapshot("AE", &bytes),
        ] {
            assert!(matches!(result, Err(CalendarError::InvalidPack)));
        }
    }
}

#[cfg(feature = "hijri-install")]
mod install {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::fs;

    #[test]
    fn replaces_only_after_validation_and_removes_download() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new.bin.zst");
        let target = dir.path().join("new.bin");
        let bin = pack::encode(ROW).unwrap();
        let archive = pack::compress_download(&bin).unwrap();
        fs::write(&target, b"old").unwrap();
        fs::write(&path, &archive).unwrap();
        assert!(pack::install_zstd(&path, [0; 32]).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"old");
        let installed = pack::install_zstd(&path, Sha256::digest(&archive).into()).unwrap();
        assert_eq!(installed, target);
        assert_eq!(fs::read(installed).unwrap(), bin);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn bad_download_preserves_both_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new.bin.zst");
        let target = dir.path().join("new.bin");
        fs::write(&target, b"old").unwrap();
        let good = pack::compress_download(&pack::encode(ROW).unwrap()).unwrap();
        for bad in [
            zstd::encode_all(bad_day(i32::MAX).as_slice(), 1).unwrap(),
            good[..good.len() - 1].to_vec(),
            [good.clone(), good].concat(),
            zstd::encode_all(&b"bad pack"[..], 1).unwrap(),
            zstd::encode_all(&vec![0; 10 * 1024 * 1024 + 1][..], 1).unwrap(),
        ] {
            fs::write(&path, &bad).unwrap();
            assert!(pack::install_zstd(&path, Sha256::digest(&bad).into()).is_err());
            assert_eq!(fs::read(&target).unwrap(), b"old");
            assert_eq!(fs::read(&path).unwrap(), bad);
        }
    }
}

#[test]
fn independent_v1_record_and_invalid_unselected_authority() {
    // AH 1 month 1, day offset zero, final ruling.
    let raw = b"\x02\0AE\0\0\0\0\0\0\0\0\x01\x09\0https://a";
    let cal = HijriCalendar::from_pack("ae", &frame(raw)).unwrap();
    assert_eq!(
        cal.gregorian(1, 1, 1).unwrap().gregorian,
        jiff::civil::date(622, 7, 19)
    );
    let mut other = raw.to_vec();
    other[2..4].copy_from_slice(b"XX");
    for (i, value) in [(12, 2), (15, b'x'), (8, 1)] {
        let mut bad = other.clone();
        bad[i] = value;
        assert!(HijriCalendar::from_pack("AE", &frame(&[raw.as_slice(), &bad].concat())).is_err());
    }
    assert!(
        HijriCalendar::from_pack("AE", &frame(&[raw.as_slice(), &other, &other].concat())).is_err()
    );
}

#[test]
#[cfg(all(feature = "hijri-mmap", not(target_arch = "wasm32")))]
fn pack_file_is_bounded_validated_and_independent_of_replacement() {
    use std::{fs, io::ErrorKind};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("calendar.bin");
    let open = || HijriCalendar::from_pack_file("ae", &path);
    assert_eq!(open().err().unwrap().kind(), ErrorKind::NotFound);
    let mut bin = pack::encode(ROW).unwrap();
    fs::write(&path, &bin).unwrap();
    let calendar = open().unwrap();
    let expected = HijriCalendar::from_pack("ae", &bin).unwrap();
    let err = HijriCalendar::from_pack_file("missing", &path)
        .err()
        .unwrap();
    assert_eq!(
        err.get_ref().unwrap().downcast_ref::<CalendarError>(),
        Some(&CalendarError::UnknownAuthority)
    );
    bin[16] ^= 1;
    fs::write(&path, &bin).unwrap();
    assert_eq!(open().err().unwrap().kind(), ErrorKind::InvalidData);
    fs::write(&path, []).unwrap();
    assert_eq!(open().err().unwrap().kind(), ErrorKind::InvalidData);
    fs::File::create(&path)
        .unwrap()
        .set_len(10 * 1024 * 1024 + 1)
        .unwrap();
    assert_eq!(open().err().unwrap().kind(), ErrorKind::InvalidData);
    assert_eq!(
        calendar.gregorian(1447, 10, 1),
        expected.gregorian(1447, 10, 1)
    );
}
