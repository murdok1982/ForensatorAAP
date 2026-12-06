use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartitionInfo {
    pub slot: u32,
    pub start_sector: u64,
    pub end_sector: u64,
    pub length_sectors: u64,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSystemInfo {
    pub fs_type: String,
    pub block_size: u64,
    pub block_count: u64,
    pub root_inode: u64,
    pub volume_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub inode: u64,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub mtime: String,
    pub atime: String,
    pub ctime: String,
    pub crtime: String,
    pub is_deleted: bool,
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEvent {
    pub timestamp: String,
    pub mtime: bool,
    pub atime: bool,
    pub ctime: bool,
    pub crtime: bool,
    pub file_name: String,
    pub inode: u64,
}

pub async fn detect_filesystem(image: &str) -> Result<Vec<PartitionInfo>> {
    let output = Command::new("mmls")
        .arg(image)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("mmls failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("Cannot determine partition system type") {
            return Ok(Vec::new());
        }
        return Err(ForensatorError::ExternalTool(format!(
            "mmls error: {}",
            stderr
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(parse_mmls_output(&stdout))
}

fn parse_mmls_output(output: &str) -> Vec<PartitionInfo> {
    let mut partitions = Vec::new();

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("Disk") || trimmed.starts_with("Total") {
            continue;
        }

        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() < 5 {
            continue;
        }

        let slot_idx = parts
            .iter()
            .position(|p| p.chars().all(|c| c.is_ascii_digit()));
        let slot = match slot_idx {
            Some(idx) => match parts[idx].parse::<u32>() {
                Ok(s) => s,
                Err(_) => continue,
            },
            None => continue,
        };

        let numeric_parts: Vec<&str> = parts
            .iter()
            .filter(|p| p.chars().all(|c| c.is_ascii_digit()))
            .copied()
            .collect();

        if numeric_parts.len() < 3 {
            continue;
        }

        let start_sector = numeric_parts[0].parse::<u64>().unwrap_or(0);
        let end_sector = numeric_parts[1].parse::<u64>().unwrap_or(0);
        let length_sectors = numeric_parts[2].parse::<u64>().unwrap_or(0);

        let description = parts[numeric_parts.len()..].join(" ");

        partitions.push(PartitionInfo {
            slot,
            start_sector,
            end_sector,
            length_sectors,
            description,
        });
    }

    partitions
}

pub async fn get_fs_info(image: &str, offset: u64) -> Result<FileSystemInfo> {
    let offset_sectors = (offset * 512).to_string();

    let output = Command::new("fsstat")
        .arg(image)
        .arg("-o")
        .arg(&offset_sectors)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("fsstat failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "fsstat error: {}",
            stderr
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_fsstat_output(&stdout)
}

fn parse_fsstat_output(output: &str) -> Result<FileSystemInfo> {
    let mut fs_type = String::new();
    let mut block_size: u64 = 0;
    let mut block_count: u64 = 0;
    let mut root_inode: u64 = 0;
    let mut volume_name: Option<String> = None;

    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("FILE SYSTEM TYPE") {
            if let Some(colon_idx) = trimmed.find(':') {
                fs_type = trimmed[colon_idx + 1..].trim().to_string();
            }
        } else if trimmed.contains("Block Size:") {
            if let Some(val) = extract_number_after_colon(trimmed) {
                block_size = val;
            }
        } else if trimmed.contains("Block Count:") {
            if let Some(val) = extract_number_after_colon(trimmed) {
                block_count = val;
            }
        } else if trimmed.contains("Root Directory:") && trimmed.contains("Inode") {
            if let Some(val) = extract_number_after_colon(trimmed) {
                root_inode = val;
            }
        } else if trimmed.contains("Volume Name") {
            if let Some(colon_idx) = trimmed.find(':') {
                let name = trimmed[colon_idx + 1..].trim().to_string();
                if !name.is_empty() {
                    volume_name = Some(name);
                }
            }
        }
    }

    if fs_type.is_empty() {
        fs_type = detect_fs_type_from_output(output);
    }

    Ok(FileSystemInfo {
        fs_type,
        block_size,
        block_count,
        root_inode,
        volume_name,
    })
}

fn extract_number_after_colon(line: &str) -> Option<u64> {
    let colon_idx = line.find(':')?;
    let after = line[colon_idx + 1..].trim();
    let num_str: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
    num_str.parse().ok()
}

fn detect_fs_type_from_output(output: &str) -> String {
    let lower = output.to_lowercase();
    if lower.contains("ntfs") {
        "NTFS".to_string()
    } else if lower.contains("fat32") || lower.contains("fat 32") {
        "FAT32".to_string()
    } else if lower.contains("fat16") || lower.contains("fat 16") {
        "FAT16".to_string()
    } else if lower.contains("ext4") {
        "ext4".to_string()
    } else if lower.contains("ext3") {
        "ext3".to_string()
    } else if lower.contains("ext2") {
        "ext2".to_string()
    } else if lower.contains("apfs") {
        "APFS".to_string()
    } else if lower.contains("hfs") {
        "HFS+".to_string()
    } else if lower.contains("ufs") {
        "UFS".to_string()
    } else {
        "Unknown".to_string()
    }
}

pub async fn list_files(image: &str, offset: u64, recursive: bool) -> Result<Vec<FileEntry>> {
    let offset_str = offset.to_string();
    let mut args = vec![
        image.to_string(),
        "-o".to_string(),
        offset_str,
        "-r".to_string(),
    ];

    if !recursive {
        args = vec![image.to_string(), "-o".to_string(), offset.to_string()];
    }

    let output = Command::new("fls")
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("fls failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "fls error: {}",
            stderr
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(parse_fls_output(&stdout))
}

fn parse_fls_output(output: &str) -> Vec<FileEntry> {
    let mut entries = Vec::new();

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let is_deleted = trimmed.starts_with("0") || trimmed.contains("(*)");
        let _is_dir = trimmed.starts_with("d/") || trimmed.starts_with("dr");

        let cleaned = trimmed
            .trim_start_matches("d/")
            .trim_start_matches("r/")
            .trim_start_matches("*/");

        let parts: Vec<&str> = cleaned.splitn(2, '\t').collect();
        if parts.is_empty() {
            continue;
        }

        let inode_str = parts[0].trim().trim_start_matches('*');
        let inode: u64 = inode_str.parse().unwrap_or(0);
        let name = if parts.len() > 1 {
            parts[1].trim().trim_matches('"').to_string()
        } else {
            String::new()
        };

        if inode == 0 && name.is_empty() {
            continue;
        }

        entries.push(FileEntry {
            inode,
            name,
            path: String::new(),
            size: 0,
            mtime: String::new(),
            atime: String::new(),
            ctime: String::new(),
            crtime: String::new(),
            is_deleted,
            sha256: None,
        });
    }

    entries
}

pub async fn get_file_metadata(image: &str, offset: u64, inode: u64) -> Result<FileEntry> {
    let offset_str = offset.to_string();
    let inode_str = inode.to_string();

    let output = Command::new("istat")
        .arg(image)
        .arg("-o")
        .arg(&offset_str)
        .arg(&inode_str)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("istat failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "istat error: {}",
            stderr
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_istat_output(inode, &stdout)
}

fn parse_istat_output(inode: u64, output: &str) -> Result<FileEntry> {
    let mut name = String::new();
    let mut size: u64 = 0;
    let mut mtime = String::new();
    let mut atime = String::new();
    let mut ctime = String::new();
    let mut crtime = String::new();

    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("Name:") {
            name = trimmed.trim_start_matches("Name:").trim().to_string();
        } else if trimmed.starts_with("Size:") {
            if let Some(val) = extract_number_after_colon(trimmed) {
                size = val;
            }
        } else if trimmed.contains("Modified:") {
            mtime = extract_timestamp_from_line(trimmed);
        } else if trimmed.contains("Accessed:") {
            atime = extract_timestamp_from_line(trimmed);
        } else if trimmed.contains("Changed:") {
            ctime = extract_timestamp_from_line(trimmed);
        } else if trimmed.contains("Created:") {
            crtime = extract_timestamp_from_line(trimmed);
        }
    }

    Ok(FileEntry {
        inode,
        name,
        path: String::new(),
        size,
        mtime,
        atime,
        ctime,
        crtime,
        is_deleted: false,
        sha256: None,
    })
}

fn extract_timestamp_from_line(line: &str) -> String {
    if let Some(colon_idx) = line.find(':') {
        let after = line[colon_idx + 1..].trim();
        if !after.is_empty() {
            return after.to_string();
        }
    }
    String::new()
}

pub async fn extract_file(image: &str, offset: u64, inode: u64, dest: &str) -> Result<String> {
    let offset_str = offset.to_string();
    let inode_str = inode.to_string();

    let output = Command::new("icat")
        .arg(image)
        .arg("-o")
        .arg(&offset_str)
        .arg(&inode_str)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("icat failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "icat error: {}",
            stderr
        )));
    }

    tokio::fs::write(dest, &output.stdout).await?;

    let sha256 = crate::forensic::hash::compute_file_sha256(std::path::Path::new(dest)).await?;

    Ok(sha256)
}

pub async fn list_deleted_files(image: &str, offset: u64) -> Result<Vec<FileEntry>> {
    let offset_str = offset.to_string();

    let output = Command::new("fls")
        .arg(image)
        .arg("-o")
        .arg(&offset_str)
        .arg("-r")
        .arg("-d")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("fls deleted failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "fls -d error: {}",
            stderr
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut entries = parse_fls_output(&stdout);
    for entry in &mut entries {
        entry.is_deleted = true;
    }

    Ok(entries)
}

pub async fn list_inodes(image: &str, offset: u64) -> Result<Vec<FileEntry>> {
    let offset_str = offset.to_string();

    let output = Command::new("ils")
        .arg(image)
        .arg("-o")
        .arg(&offset_str)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("ils failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "ils error: {}",
            stderr
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(parse_ils_output(&stdout))
}

fn parse_ils_output(output: &str) -> Vec<FileEntry> {
    let mut entries = Vec::new();

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("Inode") {
            continue;
        }

        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        let inode: u64 = parts[0].parse().unwrap_or(0);
        if inode == 0 {
            continue;
        }

        entries.push(FileEntry {
            inode,
            name: String::new(),
            path: String::new(),
            size: 0,
            mtime: String::new(),
            atime: String::new(),
            ctime: String::new(),
            crtime: String::new(),
            is_deleted: false,
            sha256: None,
        });
    }

    entries
}

pub async fn extract_block(image: &str, offset: u64, block_addr: u64) -> Result<Vec<u8>> {
    let offset_str = offset.to_string();
    let block_str = block_addr.to_string();

    let output = Command::new("blkcat")
        .arg(image)
        .arg("-o")
        .arg(&offset_str)
        .arg(&block_str)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("blkcat failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "blkcat error: {}",
            stderr
        )));
    }

    Ok(output.stdout.to_vec())
}

pub async fn generate_timeline(image: &str, offset: u64) -> Result<Vec<TimelineEvent>> {
    let offset_str = offset.to_string();

    let output = Command::new("fls")
        .arg(image)
        .arg("-o")
        .arg(&offset_str)
        .arg("-r")
        .arg("-m")
        .arg("/")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("fls timeline failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "fls -m error: {}",
            stderr
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(parse_bodyfile(&stdout))
}

fn parse_bodyfile(output: &str) -> Vec<TimelineEvent> {
    let mut events = Vec::new();

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let fields: Vec<&str> = trimmed.split('|').collect();
        if fields.len() < 10 {
            continue;
        }

        let file_name = fields[0].to_string();
        let inode: u64 = fields[1].parse().unwrap_or(0);
        let mtime_str = fields[2];
        let atime_str = fields[3];
        let ctime_str = fields[4];
        let crtime_str = fields[5];

        let timestamps = [
            (mtime_str, true, false, false, false),
            (atime_str, false, true, false, false),
            (ctime_str, false, false, true, false),
            (crtime_str, false, false, false, true),
        ];

        for (ts, is_mtime, is_atime, is_ctime, is_crtime) in &timestamps {
            let ts_trimmed = ts.trim();
            if ts_trimmed.is_empty() || ts_trimmed == "0" {
                continue;
            }

            let timestamp = convert_unix_timestamp(ts_trimmed);

            events.push(TimelineEvent {
                timestamp,
                mtime: *is_mtime,
                atime: *is_atime,
                ctime: *is_ctime,
                crtime: *is_crtime,
                file_name: file_name.clone(),
                inode,
            });
        }
    }

    events.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    events
}

fn convert_unix_timestamp(ts: &str) -> String {
    if let Ok(epoch) = ts.parse::<i64>() {
        if epoch > 0 {
            if let Some(dt) = chrono::DateTime::from_timestamp(epoch, 0) {
                return dt.to_rfc3339();
            }
        }
    }
    ts.to_string()
}
