use std::path::Path;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::error::{ForensatorError, Result};
use crate::forensic::hash;

#[derive(Debug, Clone)]
pub enum ImagingFormat {
    Raw,
    E01,
    Aff4,
}

impl std::fmt::Display for ImagingFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImagingFormat::Raw => write!(f, "raw"),
            ImagingFormat::E01 => write!(f, "e01"),
            ImagingFormat::Aff4 => write!(f, "aff4"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImagingProgress {
    pub bytes_processed: u64,
    pub total_bytes: u64,
    pub speed_bytes_per_sec: u64,
    pub eta_seconds: Option<u64>,
    pub percent: f32,
}

#[derive(Debug, Clone)]
pub struct DiskImageResult {
    pub image_path: String,
    pub sha256: String,
    pub md5: String,
    pub size_bytes: u64,
    pub format: String,
    pub verified: bool,
    pub duration_seconds: u64,
}

pub async fn acquire_disk_image(
    source: &str,
    dest: &str,
    format: ImagingFormat,
    on_progress: Option<&(dyn Fn(ImagingProgress) + Send + Sync)>,
) -> Result<DiskImageResult> {
    let start_time = std::time::Instant::now();

    let result = match format {
        ImagingFormat::Raw => acquire_dd(source, dest, on_progress).await?,
        ImagingFormat::E01 => acquire_dc3dd(source, dest, on_progress).await?,
        ImagingFormat::Aff4 => acquire_aff4(source, dest).await?,
    };

    let duration = start_time.elapsed().as_secs();

    Ok(DiskImageResult {
        image_path: result.image_path,
        sha256: result.sha256,
        md5: result.md5,
        size_bytes: result.size_bytes,
        format: result.format,
        verified: result.verified,
        duration_seconds: duration,
    })
}

async fn acquire_dd(
    source: &str,
    dest: &str,
    on_progress: Option<&(dyn Fn(ImagingProgress) + Send + Sync)>,
) -> Result<DiskImageResult> {
    let total_bytes = get_device_size(source).await.unwrap_or(0);

    let mut child = Command::new("dd")
        .arg(format!("if={}", source))
        .arg(format!("of={}", dest))
        .arg("bs=4M")
        .arg("status=progress")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| ForensatorError::ExternalTool(format!("dd failed to start: {}", e)))?;

    if let Some(stderr) = child.stderr.take() {
        let reader = BufReader::new(stderr);
        let mut lines = reader.lines();

        let re_bytes = regex::Regex::new(r"(\d+)\s+bytes").ok();
        let re_speed = regex::Regex::new(r"(\d+(?:\.\d+)?)\s+([KMG]?B)/s").ok();

        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(ref re) = re_bytes {
                if let Some(caps) = re.captures(&line) {
                    if let Some(m) = caps.get(1) {
                        let bytes_processed: u64 = m.as_str().parse().unwrap_or(0);
                        let percent = if total_bytes > 0 {
                            (bytes_processed as f64 / total_bytes as f64 * 100.0) as f32
                        } else {
                            0.0
                        };

                        let speed = re_speed.as_ref()
                            .and_then(|r| r.captures(&line))
                            .and_then(|c| c.get(1))
                            .and_then(|m| m.as_str().parse::<f64>().ok())
                            .map(|s| parse_speed(s, &line))
                            .unwrap_or(0);

                        let eta = if speed > 0 && total_bytes > 0 {
                            let remaining = total_bytes.saturating_sub(bytes_processed);
                            Some(remaining / speed)
                        } else {
                            None
                        };

                        if let Some(cb) = on_progress {
                            cb(ImagingProgress {
                                bytes_processed,
                                total_bytes: total_bytes,
                                speed_bytes_per_sec: speed,
                                eta_seconds: eta,
                                percent: percent.min(100.0),
                            });
                        }
                    }
                }
            }
        }
    }

    let status = child.wait().await
        .map_err(|e| ForensatorError::ExternalTool(format!("dd wait failed: {}", e)))?;

    if !status.success() {
        return Err(ForensatorError::ExternalTool("dd no completó exitosamente".to_string()));
    }

    let (sha256, md5) = hash::compute_file_hashes(Path::new(dest)).await?;
    let metadata = tokio::fs::metadata(dest).await?;
    let size_bytes = metadata.len();
    let verified = verify_image_integrity(dest, &sha256).await?;

    Ok(DiskImageResult {
        image_path: dest.to_string(),
        sha256,
        md5,
        size_bytes,
        format: "raw".to_string(),
        verified,
        duration_seconds: 0,
    })
}

async fn acquire_dc3dd(
    source: &str,
    dest: &str,
    on_progress: Option<&(dyn Fn(ImagingProgress) + Send + Sync)>,
) -> Result<DiskImageResult> {
    let hash_log = format!("{}.hash", dest);
    let total_bytes = get_device_size(source).await.unwrap_or(0);

    let mut child = Command::new("dc3dd")
        .arg(format!("if={}", source))
        .arg(format!("of={}", dest))
        .arg("hash=sha256,md5")
        .arg(format!("hashlog={}", hash_log))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| ForensatorError::ExternalTool(format!("dc3dd failed to start: {}", e)))?;

    if let Some(stderr) = child.stderr.take() {
        let reader = BufReader::new(stderr);
        let mut lines = reader.lines();

        let re_pct = regex::Regex::new(r"(\d+(?:\.\d+)?)%").ok();
        let re_bytes = regex::Regex::new(r"(\d+)\s+bytes").ok();

        while let Ok(Some(line)) = lines.next_line().await {
            let percent = re_pct.as_ref()
                .and_then(|r| r.captures(&line))
                .and_then(|c| c.get(1))
                .and_then(|m| m.as_str().parse::<f32>().ok())
                .unwrap_or(0.0);

            let bytes_processed = re_bytes.as_ref()
                .and_then(|r| r.captures(&line))
                .and_then(|c| c.get(1))
                .and_then(|m| m.as_str().parse::<u64>().ok())
                .unwrap_or(0);

            if let Some(cb) = on_progress {
                let speed = if bytes_processed > 0 {
                    bytes_processed
                } else {
                    0
                };

                cb(ImagingProgress {
                    bytes_processed,
                    total_bytes: total_bytes,
                    speed_bytes_per_sec: speed,
                    eta_seconds: None,
                    percent: percent.min(100.0),
                });
            }
        }
    }

    let status = child.wait().await
        .map_err(|e| ForensatorError::ExternalTool(format!("dc3dd wait failed: {}", e)))?;

    if !status.success() {
        return Err(ForensatorError::ExternalTool("dc3dd no completó exitosamente".to_string()));
    }

    let (sha256, md5) = parse_dc3dd_hashlog(&hash_log).await
        .unwrap_or_else(|_| (String::new(), String::new()));

    let (final_sha256, final_md5) = if sha256.is_empty() {
        hash::compute_file_hashes(Path::new(dest)).await?
    } else {
        (sha256, md5)
    };

    let metadata = tokio::fs::metadata(dest).await?;
    let size_bytes = metadata.len();
    let verified = verify_image_integrity(dest, &final_sha256).await?;

    Ok(DiskImageResult {
        image_path: dest.to_string(),
        sha256: final_sha256,
        md5: final_md5,
        size_bytes,
        format: "e01".to_string(),
        verified,
        duration_seconds: 0,
    })
}

async fn parse_dc3dd_hashlog(hash_log_path: &str) -> Result<(String, String)> {
    let content = tokio::fs::read_to_string(hash_log_path).await?;
    let mut sha256 = String::new();
    let mut md5 = String::new();

    let re_sha = regex::Regex::new(r"(?i)sha256[:\s]+([0-9a-f]{64})").ok();
    let re_md5 = regex::Regex::new(r"(?i)md5[:\s]+([0-9a-f]{32})").ok();

    for line in content.lines() {
        if let Some(ref re) = re_sha {
            if let Some(caps) = re.captures(line) {
                if let Some(m) = caps.get(1) {
                    sha256 = m.as_str().to_string();
                }
            }
        }
        if let Some(ref re) = re_md5 {
            if let Some(caps) = re.captures(line) {
                if let Some(m) = caps.get(1) {
                    md5 = m.as_str().to_string();
                }
            }
        }
    }

    Ok((sha256, md5))
}

async fn acquire_aff4(source: &str, dest: &str) -> Result<DiskImageResult> {
    let output = Command::new("affcopy")
        .arg("-v")
        .arg(source)
        .arg(dest)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("affcopy failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!("affcopy error: {}", stderr)));
    }

    let (sha256, md5) = hash::compute_file_hashes(Path::new(dest)).await?;
    let metadata = tokio::fs::metadata(dest).await?;
    let size_bytes = metadata.len();
    let verified = verify_image_integrity(dest, &sha256).await?;

    Ok(DiskImageResult {
        image_path: dest.to_string(),
        sha256,
        md5,
        size_bytes,
        format: "aff4".to_string(),
        verified,
        duration_seconds: 0,
    })
}

async fn get_device_size(device_path: &str) -> Result<u64> {
    if cfg!(target_os = "linux") {
        let output = Command::new("blockdev")
            .arg("--getsize64")
            .arg(device_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await;

        if let Ok(out) = output {
            let stdout = String::from_utf8_lossy(&out.stdout);
            if let Ok(size) = stdout.trim().parse::<u64>() {
                return Ok(size);
            }
        }
    }

    if cfg!(target_os = "windows") {
        let sanitized = device_path.replace('\'', "''");
        let wmi_query = format!("DeviceID='{}'", sanitized);
        let output = Command::new("wmic")
            .args(["diskdrive", "where", &wmi_query, "get", "Size", "/value"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await;

        if let Ok(out) = output {
            let stdout = String::from_utf8_lossy(&out.stdout);
            for line in stdout.lines() {
                if line.starts_with("Size=") {
                    if let Ok(size) = line.trim_start_matches("Size=").trim().parse::<u64>() {
                        return Ok(size);
                    }
                }
            }
        }
    }

    if let Ok(metadata) = tokio::fs::metadata(device_path).await {
        return Ok(metadata.len());
    }

    Ok(0)
}

pub fn is_system_drive(device_path: &str) -> bool {
    let lower = device_path.to_lowercase();

    let windows_system_patterns = [
        r"\\.\c:",
        r"\\.\d:",
        r"physicaldrive0",
    ];

    for pattern in &windows_system_patterns {
        if lower.contains(pattern) {
            return true;
        }
    }

    if lower.starts_with("c:\\") || lower.starts_with("d:\\") {
        return true;
    }

    let linux_system_patterns = [
        "/dev/sda", "/dev/nvme0n1", "/dev/vda",
        "/dev/xvda", "/dev/mmcblk0",
    ];

    for pattern in &linux_system_patterns {
        if lower == *pattern || lower.starts_with(&format!("{}p", pattern)) {
            return true;
        }
    }

    false
}

fn parse_speed(value: f64, line: &str) -> u64 {
    if line.contains("GB/s") {
        (value * 1_000_000_000.0) as u64
    } else if line.contains("MB/s") {
        (value * 1_000_000.0) as u64
    } else if line.contains("KB/s") {
        (value * 1_000.0) as u64
    } else {
        value as u64
    }
}

async fn verify_image_integrity(image_path: &str, expected_sha256: &str) -> Result<bool> {
    let computed = hash::compute_file_sha256(Path::new(image_path)).await?;
    Ok(computed == expected_sha256)
}
