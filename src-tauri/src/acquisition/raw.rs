//! Raw (bit-stream) acquisition with independent destination verification.

use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use forensator_core::hash::{hash_file, Digests};
use md5::Md5;
use sha2::Sha512;
use sha2::{Digest, Sha256};

use crate::error::{ForensatorError, Result};

#[derive(Debug)]
pub struct RawAcquisition {
    pub source_digests: Digests,
    pub destination_digests: Digests,
    pub verified: bool,
    pub source_stable: bool,
}

/// Copies `source` to a new file at `destination`, hashing the byte stream that
/// is read from the source and then hashing the destination again in a separate
/// pass. The destination digest is never reused as its own expected value.
pub fn acquire_raw(
    source: &Path,
    destination: &Path,
    cancel: &AtomicBool,
    on_progress: &(dyn Fn(u64, Option<u64>) + Send + Sync),
) -> Result<RawAcquisition> {
    let before = std::fs::metadata(source)?;
    let total = if before.is_file() {
        Some(before.len())
    } else {
        None
    };

    let mut input = std::fs::File::open(source)?;
    let mut output = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)
        .map_err(|error| {
            ForensatorError::Validation(format!(
                "no se puede crear el destino {}: {error}",
                destination.display()
            ))
        })?;

    let mut sha256 = Sha256::new();
    let mut sha512 = Sha512::new();
    let mut md5 = Md5::new();
    let mut buffer = vec![0u8; forensator_core::hash::STREAM_BUFFER_SIZE];
    let mut processed: u64 = 0;
    let mut last_report: u64 = 0;

    let result: Result<()> = (|| {
        loop {
            if cancel.load(Ordering::SeqCst) {
                return Err(ForensatorError::Forensic(
                    "adquisicion cancelada por el operador".to_string(),
                ));
            }

            let read = input.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            let chunk = &buffer[..read];
            sha256.update(chunk);
            sha512.update(chunk);
            md5.update(chunk);
            output.write_all(chunk)?;
            processed += read as u64;

            if processed - last_report >= 64 * 1024 * 1024 {
                last_report = processed;
                on_progress(processed, total);
            }
        }

        output.sync_all()?;
        Ok(())
    })();

    if let Err(error) = result {
        drop(output);
        let _ = std::fs::remove_file(destination);
        return Err(error);
    }

    on_progress(processed, total);

    let source_digests = Digests {
        sha256: hex::encode(sha256.finalize()),
        sha512: hex::encode(sha512.finalize()),
        md5: hex::encode(md5.finalize()),
        size_bytes: processed,
    };

    // Independent second pass over the destination.
    let destination_digests = hash_file(destination)?;
    let verified = source_digests.sha256 == destination_digests.sha256
        && source_digests.size_bytes == destination_digests.size_bytes;

    let after = std::fs::metadata(source)?;
    let source_stable = before.len() == after.len()
        && before.modified().ok() == after.modified().ok()
        && before.is_file() == after.is_file();

    Ok(RawAcquisition {
        source_digests,
        destination_digests,
        verified,
        source_stable,
    })
}
