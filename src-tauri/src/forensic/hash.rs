use digest::Digest;
use sha2::Sha256;
use std::path::Path;
use tokio::io::AsyncReadExt;

use crate::error::Result;

pub fn compute_sha256(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

pub fn compute_md5(data: &[u8]) -> String {
    let mut hasher = md5::Md5::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

pub async fn compute_file_hashes(path: &Path) -> Result<(String, String)> {
    let mut file = tokio::fs::File::open(path).await?;

    let mut sha256_hasher = Sha256::new();
    let mut md5_hasher = md5::Md5::new();
    let mut buffer = vec![0u8; 8192];

    loop {
        let bytes_read = file.read(&mut buffer).await?;
        if bytes_read == 0 {
            break;
        }
        sha256_hasher.update(&buffer[..bytes_read]);
        md5_hasher.update(&buffer[..bytes_read]);
    }

    let sha256 = hex::encode(sha256_hasher.finalize());
    let md5 = hex::encode(md5_hasher.finalize());

    Ok((sha256, md5))
}

pub async fn compute_file_sha256(path: &Path) -> Result<String> {
    let mut file = tokio::fs::File::open(path).await?;

    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 8192];

    loop {
        let bytes_read = file.read(&mut buffer).await?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(hex::encode(hasher.finalize()))
}
