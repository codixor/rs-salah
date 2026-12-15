use super::{MAX_FILE, decode};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

fn invalid(msg: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

/// Wrap an already validated LZ4 pack in a checksummed Zstandard frame.
pub fn compress_download(bin: &[u8]) -> io::Result<Vec<u8>> {
    decode(bin).map_err(invalid)?;
    let mut encoder = zstd::Encoder::new(Vec::new(), 12)?;
    encoder.include_checksum(true)?;
    encoder.set_pledged_src_size(Some(bin.len() as u64))?;
    encoder.write_all(bin)?;
    encoder.finish()
}

pub(super) fn bounded(input: impl Read) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    input.take(MAX_FILE as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_FILE {
        return Err(invalid("Hijri pack exceeds 10 MiB"));
    }
    Ok(bytes)
}

/// Install a trusted `.bin.zst` beside the download, replacing the prior `.bin`
/// atomically. Supply the SHA-256 of the download from a trusted release.
/// The caller must control the directory and serialize updates. The archive is
/// removed only after installation. If cleanup fails the new database is installed
/// and the error is returned. An already loaded calendar must be reopened.
pub fn install_zstd(path: impl AsRef<Path>, expected: [u8; 32]) -> io::Result<PathBuf> {
    let path = path.as_ref();
    let target = path.with_extension("");
    if path.extension().is_none_or(|s| s != "zst") || target.extension().is_none_or(|s| s != "bin")
    {
        return Err(invalid("expected a .bin.zst download"));
    }
    let archive = bounded(File::open(path)?)?;
    let bin = unpack(&archive, expected)?;
    replace(&target, &bin)?;
    fs::remove_file(path)?;
    Ok(target)
}

pub(super) fn unpack(archive: &[u8], expected: [u8; 32]) -> io::Result<Vec<u8>> {
    if archive.len() > MAX_FILE || Sha256::digest(archive)[..] != expected {
        return Err(invalid("Hijri download SHA-256 mismatch"));
    }
    let mut reader = zstd::Decoder::with_buffer(archive)?.single_frame();
    reader.window_log_max(24)?;
    let bin = bounded(&mut reader)?;
    if !reader.finish().is_empty() {
        return Err(invalid("trailing Zstandard data"));
    }
    decode(&bin).map_err(invalid)?;
    Ok(bin)
}

pub(super) fn replace(target: &Path, bin: &[u8]) -> io::Result<()> {
    let mut file = NamedTempFile::new_in(target.parent().unwrap_or(Path::new(".")))?;
    file.write_all(bin)?;
    file.as_file().sync_all()?;
    file.persist(target).map_err(|e| e.error)?;
    Ok(())
}
