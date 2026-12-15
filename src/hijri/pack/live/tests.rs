#![allow(clippy::unwrap_used)]

use super::*;
use crate::hijri::pack::{compress_download, encode};
use tempfile::tempdir;

const OLD: &str = "AE\t1447\t10\t2026-03-20\tcalendar\thttps://example.org/plan";
const NEW: &str = "AE\t1447\t10\t2026-03-21\tdecision\thttps://example.org/notice";

fn sums(pack: &[u8], archive: &[u8]) -> Vec<u8> {
    format!(
        "{:x}  hijri.bin\n{:x}  hijri.bin.zst\n",
        Sha256::digest(pack),
        Sha256::digest(archive)
    )
    .into_bytes()
}

fn fixture(manifest: Vec<u8>, archive: Vec<u8>) -> impl FnMut(&str) -> io::Result<Vec<u8>> {
    let mut responses = [(MANIFEST, manifest), (ARCHIVE, archive)].into_iter();
    move |path| {
        let (expected, data) = responses.next().unwrap();
        assert_eq!(path, expected);
        Ok(data)
    }
}

fn publish(tsv: &str) -> impl FnMut(&str) -> io::Result<Vec<u8>> {
    let bin = encode(tsv).unwrap();
    let archive = compress_download(&bin).unwrap();
    fixture(sums(&bin, &archive), archive)
}

fn expire(path: &Path) {
    File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(SystemTime::now() - CHECK_INTERVAL - Duration::from_secs(60))
        .unwrap();
}

#[test]
fn installs_once_and_applies_a_correction_when_due() {
    let root = tempdir().unwrap();
    let dir = root.path().join("cache");
    let path = dir.join(PACK);
    let first = load_with(&dir, publish(OLD));
    assert!(matches!(first.status(), RefreshStatus::Updated));
    assert_eq!(
        first
            .calendar("AE")
            .unwrap()
            .gregorian(1447, 10, 1)
            .unwrap()
            .gregorian
            .to_string(),
        "2026-03-20"
    );
    let fresh = load_with(&dir, |_| panic!("fresh cache must not use the network"));
    assert!(matches!(fresh.status(), RefreshStatus::Fresh));
    expire(&path);
    let next = load_with(&dir, publish(NEW));
    assert!(matches!(next.status(), RefreshStatus::Updated));
    assert_eq!(
        next.calendar("ae")
            .unwrap()
            .gregorian(1447, 10, 1)
            .unwrap()
            .gregorian
            .to_string(),
        "2026-03-21"
    );
    assert!(matches!(
        next.calendar("SA"),
        Err(CalendarError::UnknownAuthority)
    ));
    assert_eq!(fs::read(&path).unwrap(), next.as_bytes());
    assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
}

#[test]
fn unchanged_digest_skips_archive_and_renews_freshness() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(PACK);
    let bin = encode(OLD).unwrap();
    fs::write(&path, &bin).unwrap();
    expire(&path);
    let checked = load_with(dir.path(), |name| {
        assert_eq!(name, MANIFEST);
        Ok(sums(&bin, b"another encoding"))
    });
    assert!(matches!(checked.status(), RefreshStatus::Unchanged));
    assert!(read_cache(&path).unwrap().fresh);
    assert_eq!(fs::read(path).unwrap(), bin);
}

#[test]
fn offline_fallback_preserves_the_latest_valid_snapshot() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(PACK);
    let offline = |_: &str| Err(io::Error::other("offline"));
    let first = load_with(dir.path(), offline);
    assert!(matches!(first.status(), RefreshStatus::Bundled(_)));
    assert_eq!(first.as_bytes(), ANNOUNCEMENTS.as_bytes());
    assert!(first.calendar("AE").is_ok());
    assert!(!path.exists());
    let saved = load_with(dir.path(), publish(NEW));
    expire(&path);
    let stale = load_with(dir.path(), offline);
    assert!(matches!(stale.status(), RefreshStatus::Cached(_)));
    assert_eq!(stale.as_bytes(), saved.as_bytes());
    assert!(!read_cache(&path).unwrap().fresh);
    fs::write(&path, b"invalid").unwrap();
    assert!(matches!(
        load_with(dir.path(), offline).status(),
        RefreshStatus::Bundled(_)
    ));
    assert!(matches!(
        load_with(dir.path(), publish(NEW)).status(),
        RefreshStatus::Updated
    ));
}

#[test]
fn rejects_wrong_hashes_trailing_frames_and_invalid_packs_without_overwriting() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(PACK);
    let old = encode(OLD).unwrap();
    let bin = encode(NEW).unwrap();
    let archive = compress_download(&bin).unwrap();
    let trailing = [archive.as_slice(), archive.as_slice()].concat();
    let malformed = zstd::encode_all(&b"bad pack"[..], 1).unwrap();
    fs::write(&path, &old).unwrap();
    expire(&path);
    for (manifest, body) in [
        (sums(&bin, b"other"), archive.clone()),
        (sums(b"other", &archive), archive),
        (sums(&bin, &trailing), trailing),
        (sums(b"bad pack", &malformed), malformed),
    ] {
        let result = load_with(dir.path(), fixture(manifest, body));
        assert!(matches!(result.status(), RefreshStatus::Cached(_)));
        assert_eq!(fs::read(&path).unwrap(), old);
        assert!(!read_cache(&path).unwrap().fresh);
    }
}

#[test]
fn rejects_ambiguous_or_unbounded_manifests_before_downloading() {
    let dir = tempdir().unwrap();
    let good = sums(b"bin", b"archive");
    for bad in [
        Vec::new(),
        vec![b'a'; MAX_MANIFEST + 1],
        vec![0xff; 4],
        good[..76].to_vec(),
        [good.as_slice(), good.as_slice()].concat(),
        String::from_utf8(good.clone())
            .unwrap()
            .replace("hijri.bin.zst", "../hijri.bin.zst")
            .into_bytes(),
        [b"x".as_slice(), &good[1..]].concat(),
    ] {
        let result = load_with(dir.path(), |name| {
            assert_eq!(name, MANIFEST);
            Ok(bad.clone())
        });
        assert!(matches!(result.status(), RefreshStatus::Bundled(_)));
    }
    assert!(!dir.path().join(PACK).exists());
}
