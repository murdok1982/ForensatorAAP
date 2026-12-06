//! Streaming digest engine.
//!
//! SHA-256 is mandatory. SHA-512 is optional but always available here. MD5 is
//! computed for interoperability with legacy forensic tooling only; it MUST NOT
//! be presented as a modern integrity guarantee.

use std::io::Read;
use std::path::Path;

use md5::Md5;
use sha2::{Digest, Sha256, Sha512};

use crate::error::{CoreError, Result};

pub const STREAM_BUFFER_SIZE: usize = 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Digests {
    pub sha256: String,
    pub sha512: String,
    pub md5: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashAlgorithm {
    Sha256,
    Sha512,
    Md5,
}

impl HashAlgorithm {
    pub fn as_str(&self) -> &'static str {
        match self {
            HashAlgorithm::Sha256 => "SHA-256",
            HashAlgorithm::Sha512 => "SHA-512",
            HashAlgorithm::Md5 => "MD5",
        }
    }
}

pub fn hash_bytes(data: &[u8]) -> Digests {
    let mut sha256 = Sha256::new();
    let mut sha512 = Sha512::new();
    let mut md5 = Md5::new();
    sha256.update(data);
    sha512.update(data);
    md5.update(data);
    Digests {
        sha256: hex::encode(sha256.finalize()),
        sha512: hex::encode(sha512.finalize()),
        md5: hex::encode(md5.finalize()),
        size_bytes: data.len() as u64,
    }
}

/// Hashes every byte produced by `reader` in a single pass.
pub fn hash_reader<R: Read>(mut reader: R) -> Result<Digests> {
    let mut sha256 = Sha256::new();
    let mut sha512 = Sha512::new();
    let mut md5 = Md5::new();
    let mut buffer = vec![0u8; STREAM_BUFFER_SIZE];
    let mut size_bytes: u64 = 0;

    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        let chunk = &buffer[..read];
        sha256.update(chunk);
        sha512.update(chunk);
        md5.update(chunk);
        size_bytes += read as u64;
    }

    Ok(Digests {
        sha256: hex::encode(sha256.finalize()),
        sha512: hex::encode(sha512.finalize()),
        md5: hex::encode(md5.finalize()),
        size_bytes,
    })
}

pub fn hash_file(path: &Path) -> Result<Digests> {
    let file = std::fs::File::open(path)?;
    hash_reader(std::io::BufReader::new(file))
}

/// Hashes a file while feeding every read chunk to `on_chunk`. Used by the
/// acquisition engine so the source digest and the bytes written are produced
/// from the same read pass.
pub fn hash_file_with<F>(path: &Path, mut on_chunk: F) -> Result<Digests>
where
    F: FnMut(&[u8]) -> Result<()>,
{
    let mut file = std::io::BufReader::new(std::fs::File::open(path)?);
    let mut sha256 = Sha256::new();
    let mut sha512 = Sha512::new();
    let mut md5 = Md5::new();
    let mut buffer = vec![0u8; STREAM_BUFFER_SIZE];
    let mut size_bytes: u64 = 0;

    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        let chunk = &buffer[..read];
        sha256.update(chunk);
        sha512.update(chunk);
        md5.update(chunk);
        size_bytes += read as u64;
        on_chunk(chunk)?;
    }

    Ok(Digests {
        sha256: hex::encode(sha256.finalize()),
        sha512: hex::encode(sha512.finalize()),
        md5: hex::encode(md5.finalize()),
        size_bytes,
    })
}

pub fn hash_file_with_algorithm(path: &Path, algorithm: HashAlgorithm) -> Result<String> {
    let mut file = std::io::BufReader::new(std::fs::File::open(path)?);
    let mut buffer = vec![0u8; STREAM_BUFFER_SIZE];
    let mut sha256 = Sha256::new();
    let mut sha512 = Sha512::new();
    let mut md5 = Md5::new();

    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        match algorithm {
            HashAlgorithm::Sha256 => sha256.update(&buffer[..read]),
            HashAlgorithm::Sha512 => sha512.update(&buffer[..read]),
            HashAlgorithm::Md5 => md5.update(&buffer[..read]),
        }
    }

    let value = match algorithm {
        HashAlgorithm::Sha256 => hex::encode(sha256.finalize()),
        HashAlgorithm::Sha512 => hex::encode(sha512.finalize()),
        HashAlgorithm::Md5 => hex::encode(md5.finalize()),
    };
    if value.is_empty() {
        return Err(CoreError::Integrity("empty digest".to_string()));
    }
    Ok(value)
}

/// Compares two manifests/reports by digest. Returns `Err` when either side is
/// missing, which prevents a vacuous "match".
pub fn require_match(expected: Option<&str>, actual: &str, label: &str) -> Result<()> {
    match expected {
        None => Err(CoreError::Integrity(format!(
            "{label}: no independent reference digest available"
        ))),
        Some(expected) if expected.eq_ignore_ascii_case(actual) => Ok(()),
        Some(expected) => Err(CoreError::Integrity(format!(
            "{label}: digest mismatch (expected {expected}, computed {actual})"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    // NIST/RFC test vectors.
    #[test]
    fn known_vectors_empty() {
        let d = hash_bytes(b"");
        assert_eq!(
            d.sha256,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(d.md5, "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(d.size_bytes, 0);
    }

    #[test]
    fn known_vectors_abc() {
        let d = hash_bytes(b"abc");
        assert_eq!(
            d.sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(d.md5, "900150983cd24fb0d6963f7d28e17f72");
    }

    #[test]
    fn streaming_matches_in_memory() {
        let payload = vec![0x41u8; 3 * 1024 * 1024 + 17];
        let streamed = hash_reader(Cursor::new(&payload)).unwrap();
        let memory = hash_bytes(&payload);
        assert_eq!(streamed, memory);
        assert_eq!(streamed.size_bytes, payload.len() as u64);
    }

    #[test]
    fn missing_reference_never_matches() {
        assert!(require_match(None, "abc", "dest").is_err());
        assert!(require_match(Some("abc"), "abc", "dest").is_ok());
        assert!(require_match(Some("abc"), "abd", "dest").is_err());
    }
}
