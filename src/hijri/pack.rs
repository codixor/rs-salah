//! Portable offline Hijri packs. A single LZ4 block shares repeated source URLs
//! across months. The outer Zstandard layer is only needed for distribution.
//!
//! Version 1 uses little-endian integers. The eight-byte magic is followed by
//! decoded length, compressed length and CRC32 of the decoded records (all u32).
//! Each record has an authority, zero-based AH month (u32), days since the civil
//! epoch (i32), decision flag (u8) and source. Strings are u16-length UTF-8.
//! Only published records are stored. Forecasts and observances remain local.

use super::{CalendarError, HijriCalendar, Origin, Records, insert_record, parse_records, select};
use CalendarError::InvalidPack;
use lz4_flex::block;

#[cfg(feature = "hijri-install")]
mod install;
#[cfg(feature = "hijri-install")]
pub use install::{compress_download, install_zstd};

#[cfg(feature = "hijri-live")]
mod live;
#[cfg(feature = "hijri-live")]
pub use live::{LiveCalendar, RefreshStatus};

const MAGIC: &[u8; 8] = b"RSHJ\0\x01\0\0";
const MAX_RAW: usize = 8 * 1024 * 1024;
#[cfg(any(
    feature = "hijri-install",
    all(feature = "hijri-mmap", not(target_arch = "wasm32"))
))]
const MAX_FILE: usize = 10 * 1024 * 1024;

fn put_string(buf: &mut Vec<u8>, s: &str) -> Result<(), CalendarError> {
    buf.extend(
        u16::try_from(s.len())
            .map_err(|_| InvalidPack)?
            .to_le_bytes(),
    );
    buf.extend(s.as_bytes());
    Ok(())
}

/// Validate the whole TSV and produce a deterministic installed database.
/// Comments, input ordering and line endings do not affect the output.
pub fn encode(text: &str) -> Result<Vec<u8>, CalendarError> {
    let mut raw = Vec::new();
    for (id, starts) in parse_records(text)? {
        for (i, start) in starts {
            let Origin::Publication { decision, source } = start.origin else {
                return Err(InvalidPack);
            };
            put_string(&mut raw, &id)?;
            raw.extend((i as u32).to_le_bytes());
            raw.extend((start.day as i32).to_le_bytes());
            raw.push(u8::from(decision));
            put_string(&mut raw, &source)?;
            if raw.len() > MAX_RAW {
                return Err(InvalidPack);
            }
        }
    }
    if raw.is_empty() {
        return Err(InvalidPack);
    }
    let compressed = block::compress(&raw);
    let mut out = MAGIC.to_vec();
    out.extend((raw.len() as u32).to_le_bytes());
    out.extend((compressed.len() as u32).to_le_bytes());
    out.extend(crc32fast::hash(&raw).to_le_bytes());
    out.extend(compressed);
    Ok(out)
}

fn take<const N: usize>(src: &mut &[u8]) -> Result<[u8; N], CalendarError> {
    let (head, rest) = src.split_first_chunk::<N>().ok_or(InvalidPack)?;
    *src = rest;
    Ok(*head)
}

fn string<'a>(src: &mut &'a [u8]) -> Result<&'a str, CalendarError> {
    let len = usize::from(u16::from_le_bytes(take(src)?));
    let (head, rest) = src.split_at_checked(len).ok_or(InvalidPack)?;
    *src = rest;
    std::str::from_utf8(head).map_err(|_| InvalidPack)
}

pub(super) fn decode(mut bytes: &[u8]) -> Result<Records, CalendarError> {
    if &take(&mut bytes)? != MAGIC {
        return Err(InvalidPack);
    }
    let size = u32::from_le_bytes(take(&mut bytes)?) as usize;
    let packed = u32::from_le_bytes(take(&mut bytes)?) as usize;
    let crc = u32::from_le_bytes(take(&mut bytes)?);
    if !(1..=MAX_RAW).contains(&size)
        || packed != bytes.len()
        || packed > block::get_maximum_output_size(size)
    {
        return Err(InvalidPack);
    }
    let mut raw = vec![0; size];
    if block::decompress_into(bytes, &mut raw).map_err(|_| InvalidPack)? != size
        || crc32fast::hash(&raw) != crc
    {
        return Err(InvalidPack);
    }
    let mut src = raw.as_slice();
    let mut all = Records::new();
    while !src.is_empty() {
        let id = string(&mut src)?;
        let month = i64::from(u32::from_le_bytes(take(&mut src)?));
        let day = i64::from(i32::from_le_bytes(take(&mut src)?));
        // Match the Gregorian date range enforced by the TSV parser.
        super::epoch()
            .checked_add(jiff::Span::new().try_days(day).map_err(|_| InvalidPack)?)
            .map_err(|_| InvalidPack)?;
        let decision = match take(&mut src)? {
            [0] => false,
            [1] => true,
            _ => return Err(InvalidPack),
        };
        let source = string(&mut src)?;
        insert_record(&mut all, id, month, day, decision, source).ok_or(InvalidPack)?;
    }
    Ok(all)
}

impl HijriCalendar {
    /// Open an installed binary pack with the safe read-only rs-mmap API.
    /// Ordinary files use a bounded snapshot. All bytes are validated by
    /// [Self::from_pack] and the returned calendar owns the decoded records.
    /// Authenticate the file separately before opening it.
    ///
    /// File errors retain their I/O kind. Invalid data and unknown authorities
    /// return an InvalidData error containing the original [CalendarError].
    #[cfg(all(feature = "hijri-mmap", not(target_arch = "wasm32")))]
    pub fn from_pack_file(
        authority: &str,
        path: impl AsRef<std::path::Path>,
    ) -> std::io::Result<Self> {
        use std::io::{Error, ErrorKind::InvalidData};
        let bytes = rs_mmap::MmapOptions::new()
            .path(path)
            .max_snapshot(MAX_FILE)
            .open()
            .map_err(|e| match e {
                rs_mmap::MmapError::Io(io) => io,
                other => Error::new(InvalidData, other),
            })?;
        // The snapshot limit does not apply to OS-verified immutable mappings.
        if bytes.len() > MAX_FILE {
            return Err(Error::new(InvalidData, InvalidPack));
        }
        Self::from_pack(authority, bytes.as_slice()).map_err(|e| Error::new(InvalidData, e))
    }

    /// Load a trusted installed pack. All records are checked before selecting
    /// the authority. CRC detects accidental damage. Authenticate updates separately.
    pub fn from_pack(authority: &str, bytes: &[u8]) -> Result<Self, CalendarError> {
        select(decode(bytes)?, authority)
    }
}
