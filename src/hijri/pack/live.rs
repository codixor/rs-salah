use super::{CalendarError, HijriCalendar, MAX_FILE, decode, install};
use crate::hijri::ANNOUNCEMENTS;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
    time::{Duration, SystemTime},
};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

#[cfg(test)]
mod tests;

const ROOT: &str = "https://hijri.zaad.live";
const MANIFEST: &str = "SHA256SUMS";
const PACK: &str = "hijri.bin";
const ARCHIVE: &str = "hijri.bin.zst";
const MAX_MANIFEST: usize = 1024;
const CHECK_INTERVAL: Duration = Duration::from_secs(3600);

/// Outcome of opening an automatically refreshed Hijri snapshot.
#[derive(Debug)]
#[non_exhaustive]
pub enum RefreshStatus {
    /// The validated local pack was checked less than an hour ago.
    Fresh,
    /// A new pack passed verification and was installed.
    Updated,
    /// The server confirmed the installed pack is current.
    Unchanged,
    /// The update failed. The previous validated pack is still in use.
    Cached(io::Error),
    /// The update failed and no valid local pack was available.
    Bundled(io::Error),
}

/// A point-in-time snapshot shared by all authorities. Requires `hijri-live`.
///
/// Use a private, application-owned directory and serialize refreshes there.
/// Loading can perform blocking HTTPS requests. Call from a blocking thread and
/// reload on app resume or periodically to pick up later announcements.
/// No background thread is started. Offline callers can inspect [Self::status].
pub struct LiveCalendar {
    bytes: Option<Vec<u8>>,
    status: RefreshStatus,
}

impl LiveCalendar {
    /// Open the cache, checking the official Worker if missing, invalid or an hour old.
    /// Falls back to the last valid cache, then the bundled calendar, on failure.
    pub fn load(directory: impl AsRef<Path>) -> Self {
        load_with(directory.as_ref(), client())
    }

    /// Check immediately even for a fresh cache. Returns true only after installing
    /// a different pack. Errors are reported directly, without a fallback.
    pub fn refresh(directory: impl AsRef<Path>) -> io::Result<bool> {
        let path = directory.as_ref().join(PACK);
        let cached = read_cache(&path);
        Ok(update(&path, cached.as_ref(), client())?.is_some())
    }

    /// Check for a stale or bundled fallback before presenting a date.
    pub fn status(&self) -> &RefreshStatus {
        &self.status
    }

    /// Open the selected authority. Unknown authorities remain errors even offline.
    pub fn calendar(&self, authority: &str) -> Result<HijriCalendar, CalendarError> {
        HijriCalendar::from_snapshot(authority, self.as_bytes())
    }

    /// Installed binary pack, or bundled TSV bytes when no pack was usable.
    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.as_deref().unwrap_or(ANNOUNCEMENTS.as_bytes())
    }
}

struct Cached {
    bytes: Vec<u8>,
    fresh: bool,
}

fn read_cache(path: &Path) -> Option<Cached> {
    let metadata = fs::symlink_metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_FILE as u64 {
        return None;
    }
    let bytes = install::bounded(File::open(path).ok()?).ok()?;
    decode(&bytes).ok()?;
    let fresh = metadata
        .modified()
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age < CHECK_INTERVAL);
    Some(Cached { bytes, fresh })
}

fn load_with(dir: &Path, fetch: impl FnMut(&str) -> io::Result<Vec<u8>>) -> LiveCalendar {
    let path = dir.join(PACK);
    let cached = read_cache(&path);
    let status = if cached.as_ref().is_some_and(|c| c.fresh) {
        RefreshStatus::Fresh
    } else {
        match update(&path, cached.as_ref(), fetch) {
            Ok(Some(bytes)) => {
                return LiveCalendar {
                    bytes: Some(bytes),
                    status: RefreshStatus::Updated,
                };
            }
            Ok(None) => RefreshStatus::Unchanged,
            Err(err) if cached.is_some() => RefreshStatus::Cached(err),
            Err(err) => RefreshStatus::Bundled(err),
        }
    };
    LiveCalendar {
        bytes: cached.map(|c| c.bytes),
        status,
    }
}

// Only the two fixed Worker paths can be requested. A checksum file retrieved
// over the same HTTPS connection is an integrity check, not a separate signature.
fn client() -> impl FnMut(&str) -> io::Result<Vec<u8>> {
    let agent = ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(10)))
        .user_agent(concat!(
            "rs-salah/",
            env!("CARGO_PKG_VERSION"),
            " (+https://github.com/codixor/rs-salah)"
        ))
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .new_agent();
    move |file| {
        let limit = if file == MANIFEST {
            MAX_MANIFEST
        } else {
            MAX_FILE
        };
        let mut response = agent
            .get(format!("{ROOT}/{file}"))
            .header("Accept-Encoding", "identity")
            .call()
            .map_err(io::Error::other)?;
        if response.status() != 200 {
            return Err(io::Error::other(format!(
                "Hijri download returned {}",
                response.status()
            )));
        }
        let mut data = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(limit as u64 + 1)
            .read_to_end(&mut data)?;
        if data.len() > limit {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "oversized Hijri response",
            ));
        }
        Ok(data)
    }
}

fn digests(data: &[u8]) -> io::Result<([u8; 32], [u8; 32])> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid Hijri SHA256SUMS");
    if data.len() > MAX_MANIFEST || !data.is_ascii() {
        return Err(invalid());
    }
    let mut pack = None;
    let mut archive = None;
    for line in std::str::from_utf8(data).map_err(|_| invalid())?.lines() {
        let (hex, name) = line.split_once("  ").ok_or_else(invalid)?;
        let slot = match name {
            PACK if pack.is_none() => &mut pack,
            ARCHIVE if archive.is_none() => &mut archive,
            _ => return Err(invalid()),
        };
        if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(invalid());
        }
        let mut hash = [0; 32];
        for (n, byte) in hash.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[n * 2..n * 2 + 2], 16).map_err(|_| invalid())?;
        }
        *slot = Some(hash);
    }
    Ok((pack.ok_or_else(invalid)?, archive.ok_or_else(invalid)?))
}

fn update(
    path: &Path,
    cached: Option<&Cached>,
    mut fetch: impl FnMut(&str) -> io::Result<Vec<u8>>,
) -> io::Result<Option<Vec<u8>>> {
    let (expected_bin, expected_zst) = digests(&fetch(MANIFEST)?)?;
    if cached.is_some_and(|c| Sha256::digest(&c.bytes)[..] == expected_bin) {
        // Record the last successful check without rewriting the database.
        File::options()
            .write(true)
            .open(path)?
            .set_modified(SystemTime::now())?;
        return Ok(None);
    }
    let bin = install::unpack(&fetch(ARCHIVE)?, expected_zst)?;
    if Sha256::digest(&bin)[..] != expected_bin {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "installed Hijri SHA-256 mismatch",
        ));
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    install::replace(path, &bin)?;
    Ok(Some(bin))
}
