//! Build and install offline Hijri snapshots.
#![forbid(unsafe_code)]
use rs_salah::hijri::pack::{compress_download, encode, install_zstd};
use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        #[cfg(feature = "hijri-live")]
        [cmd, dir] if cmd == "update" => {
            let changed = rs_salah::hijri::pack::LiveCalendar::refresh(dir)?;
            let action = if changed { "Installed" } else { "Already current" };
            println!("{action} {}", Path::new(dir).join("hijri.bin").display());
        }
        #[cfg(not(feature = "hijri-live"))]
        [cmd, _] if cmd == "update" => return Err("update requires the hijri-live feature".into()),
        [cmd, input, output] if cmd == "build" => {
            let bin = encode(&fs::read_to_string(input)?)?;
            let download = compress_download(&bin)?;
            let dir = Path::new(output);
            // A fresh directory prevents overwriting the source or a live install.
            fs::create_dir(dir)?;
            let mut sums = String::new();
            for (name, bytes) in [("hijri.bin", bin), ("hijri.bin.zst", download)] {
                fs::write(dir.join(name), &bytes)?;
                let digest = Sha256::digest(&bytes);
                println!("{name}  {} bytes  {digest:x}", bytes.len());
                sums.push_str(&format!("{digest:x}  {name}\n"));
            }
            fs::write(dir.join("SHA256SUMS"), sums)?;
        }
        [cmd, input, hash] if cmd == "install" => {
            let hash = hash.to_str().filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                .ok_or("expected the 64 hexadecimal digits of the trusted download SHA-256")?;
            let mut digest = [0; 32];
            for (n, byte) in digest.iter_mut().enumerate() {
                *byte = u8::from_str_radix(&hash[n*2..n*2+2], 16)?;
            }
            println!("Installed {}", install_zstd(input, digest)?.display());
        }
        _ => return Err("usage: hijri-pack build <snapshot.tsv> <new-directory> | install <hijri.bin.zst> <download-sha256> | update <cache-directory>".into()),
    }
    Ok(())
}
