use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AntiForensicFinding {
    pub technique: AntiForensicTechnique,
    pub severity: String,
    pub description: String,
    pub evidence: String,
    pub file_path: Option<String>,
    pub inode: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AntiForensicTechnique {
    Timestomping,
    AlternateDataStream,
    FileSlack,
    UnallocatedSpace,
    Steganography,
    DataWiping,
    LogClearing,
    FileHiding,
    RegistryManipulation,
}

impl std::fmt::Display for AntiForensicTechnique {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AntiForensicTechnique::Timestomping => write!(f, "Timestomping"),
            AntiForensicTechnique::AlternateDataStream => write!(f, "AlternateDataStream"),
            AntiForensicTechnique::FileSlack => write!(f, "FileSlack"),
            AntiForensicTechnique::UnallocatedSpace => write!(f, "UnallocatedSpace"),
            AntiForensicTechnique::Steganography => write!(f, "Steganography"),
            AntiForensicTechnique::DataWiping => write!(f, "DataWiping"),
            AntiForensicTechnique::LogClearing => write!(f, "LogClearing"),
            AntiForensicTechnique::FileHiding => write!(f, "FileHiding"),
            AntiForensicTechnique::RegistryManipulation => write!(f, "RegistryManipulation"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimestompEvidence {
    pub file_path: String,
    pub inode: u64,
    pub standard_info_mtime: String,
    pub filename_mtime: String,
    pub standard_info_atime: String,
    pub filename_atime: String,
    pub standard_info_ctime: String,
    pub filename_ctime: String,
    pub standard_info_crtime: String,
    pub filename_crtime: String,
    pub suspicious: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntropyResult {
    pub file_path: String,
    pub overall_entropy: f64,
    pub block_entropies: Vec<BlockEntropy>,
    pub is_suspicious: bool,
    pub assessment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockEntropy {
    pub offset: u64,
    pub size: u64,
    pub entropy: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AntiForensicReport {
    pub timestomping: Vec<TimestompEvidence>,
    pub ads_findings: Vec<AntiForensicFinding>,
    pub file_slack: Vec<AntiForensicFinding>,
    pub unallocated_analysis: Vec<AntiForensicFinding>,
    pub steganography: Vec<EntropyResult>,
    pub data_wiping: Vec<AntiForensicFinding>,
    pub log_clearing: Vec<AntiForensicFinding>,
    pub total_findings: usize,
}

pub async fn detect_timestomping(image: &str, offset: u64) -> Result<Vec<TimestompEvidence>> {
    let offset_str = offset.to_string();

    let output = Command::new("istat")
        .arg(image)
        .arg("-o")
        .arg(&offset_str)
        .arg("2")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    let mut findings = Vec::new();

    if let Ok(out) = output {
        if out.status.success() {
            let stdout = String::from_utf8_lossy(&out.stdout);
            if let Some(evidence) = parse_istat_timestomping("", 2, &stdout) {
                findings.push(evidence);
            }
        }
    }

    let fls_output = Command::new("fls")
        .arg(image)
        .arg("-o")
        .arg(&offset_str)
        .arg("-r")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    if let Ok(out) = fls_output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        let inodes = extract_inodes_from_fls(&stdout);

        for inode in inodes.iter().take(100) {
            let istat_out = Command::new("istat")
                .arg(image)
                .arg("-o")
                .arg(&offset_str)
                .arg(inode.to_string())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output()
                .await;

            if let Ok(out) = istat_out {
                if out.status.success() {
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    if let Some(evidence) = parse_istat_timestomping("", *inode, &stdout) {
                        if evidence.suspicious {
                            findings.push(evidence);
                        }
                    }
                }
            }
        }
    }

    Ok(findings)
}

fn parse_istat_timestomping(
    file_path: &str,
    inode: u64,
    output: &str,
) -> Option<TimestompEvidence> {
    let mut si_mtime = String::new();
    let mut fn_mtime = String::new();
    let mut si_atime = String::new();
    let mut fn_atime = String::new();
    let mut si_ctime = String::new();
    let mut fn_ctime = String::new();
    let mut si_crtime = String::new();
    let mut fn_crtime = String::new();
    let mut in_si_section = false;
    let mut in_fn_section = false;

    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed.contains("$STANDARD_INFORMATION") {
            in_si_section = true;
            in_fn_section = false;
            continue;
        }
        if trimmed.contains("$FILE_NAME") {
            in_fn_section = true;
            in_si_section = false;
            continue;
        }

        if in_si_section {
            if trimmed.contains("Modified:") {
                si_mtime = extract_ts(trimmed);
            } else if trimmed.contains("Accessed:") {
                si_atime = extract_ts(trimmed);
            } else if trimmed.contains("Changed:") {
                si_ctime = extract_ts(trimmed);
            } else if trimmed.contains("Created:") || trimmed.contains("Born:") {
                si_crtime = extract_ts(trimmed);
            }
        }

        if in_fn_section {
            if trimmed.contains("Modified:") {
                fn_mtime = extract_ts(trimmed);
            } else if trimmed.contains("Accessed:") {
                fn_atime = extract_ts(trimmed);
            } else if trimmed.contains("Changed:") {
                fn_ctime = extract_ts(trimmed);
            } else if trimmed.contains("Created:") || trimmed.contains("Born:") {
                fn_crtime = extract_ts(trimmed);
            }
        }
    }

    let suspicious = compare_timestamps(&si_mtime, &fn_mtime)
        || compare_timestamps(&si_ctime, &fn_ctime)
        || compare_timestamps(&si_crtime, &fn_crtime);

    let reason = if suspicious {
        let mut reasons = Vec::new();
        if compare_timestamps(&si_mtime, &fn_mtime) {
            reasons.push("MTime mismatch SI vs FN");
        }
        if compare_timestamps(&si_ctime, &fn_ctime) {
            reasons.push("CTime mismatch SI vs FN");
        }
        if compare_timestamps(&si_crtime, &fn_crtime) {
            reasons.push("CRTime mismatch SI vs FN");
        }
        reasons.join("; ")
    } else {
        String::new()
    };

    Some(TimestompEvidence {
        file_path: file_path.to_string(),
        inode,
        standard_info_mtime: si_mtime,
        filename_mtime: fn_mtime,
        standard_info_atime: si_atime,
        filename_atime: fn_atime,
        standard_info_ctime: si_ctime,
        filename_ctime: fn_ctime,
        standard_info_crtime: si_crtime,
        filename_crtime: fn_crtime,
        suspicious,
        reason,
    })
}

fn compare_timestamps(ts1: &str, ts2: &str) -> bool {
    if ts1.is_empty() || ts2.is_empty() {
        return false;
    }
    ts1.trim() != ts2.trim()
}

fn extract_ts(line: &str) -> String {
    if let Some(colon_idx) = line.rfind(':') {
        let after = line[colon_idx + 1..].trim();
        if !after.is_empty() {
            return after.to_string();
        }
    }
    String::new()
}

fn extract_inodes_from_fls(output: &str) -> Vec<u64> {
    let mut inodes = Vec::new();

    for line in output.lines() {
        let trimmed = line.trim();
        let cleaned = trimmed
            .trim_start_matches("d/")
            .trim_start_matches("r/")
            .trim_start_matches("*/");

        let parts: Vec<&str> = cleaned.splitn(2, '\t').collect();
        if let Some(inode_str) = parts.first() {
            let inode_clean = inode_str.trim().trim_start_matches('*');
            if let Ok(inode) = inode_clean.parse::<u64>() {
                if inode > 0 {
                    inodes.push(inode);
                }
            }
        }
    }

    inodes
}

pub async fn detect_alternate_data_streams(
    image: &str,
    offset: u64,
) -> Result<Vec<AntiForensicFinding>> {
    let offset_str = offset.to_string();

    let output = Command::new("fls")
        .arg(image)
        .arg("-o")
        .arg(&offset_str)
        .arg("-r")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("fls ADS failed: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut findings = Vec::new();

    for line in stdout.lines() {
        if line.contains(':') && (line.contains("$DATA") || line.contains(":$")) {
            let parts: Vec<&str> = line.splitn(2, '\t').collect();
            let inode_str = parts
                .first()
                .unwrap_or(&"")
                .trim()
                .trim_start_matches('*')
                .trim_start_matches("d/")
                .trim_start_matches("r/");

            let name = parts.get(1).unwrap_or(&"").trim().to_string();

            let inode: u64 = inode_str.parse().unwrap_or(0);

            findings.push(AntiForensicFinding {
                technique: AntiForensicTechnique::AlternateDataStream,
                severity: "high".to_string(),
                description: format!("Alternate Data Stream detected: {}", name),
                evidence: line.to_string(),
                file_path: Some(name),
                inode: Some(inode),
            });
        }
    }

    Ok(findings)
}

pub async fn analyze_file_slack(image: &str, offset: u64) -> Result<Vec<AntiForensicFinding>> {
    let offset_str = offset.to_string();

    let output = Command::new("blkls")
        .arg(image)
        .arg("-o")
        .arg(&offset_str)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    let mut findings = Vec::new();

    if let Ok(out) = output {
        if out.status.success() {
            let data = &out.stdout;
            let entropy = calculate_entropy(data);

            if entropy > 7.5 {
                findings.push(AntiForensicFinding {
                    technique: AntiForensicTechnique::FileSlack,
                    severity: "medium".to_string(),
                    description: format!(
                        "High entropy in slack space ({:.2} bits/byte) - possible hidden data",
                        entropy
                    ),
                    evidence: format!("Entropy: {:.2} bits/byte", entropy),
                    file_path: None,
                    inode: None,
                });
            }

            let printable_strings = extract_printable_strings(data, 8);
            let suspicious_strings: Vec<&String> = printable_strings
                .iter()
                .filter(|s| {
                    let lower = s.to_lowercase();
                    lower.contains("password")
                        || lower.contains("secret")
                        || lower.contains("key")
                        || lower.contains("http")
                })
                .collect();

            if !suspicious_strings.is_empty() {
                findings.push(AntiForensicFinding {
                    technique: AntiForensicTechnique::FileSlack,
                    severity: "medium".to_string(),
                    description: format!(
                        "Suspicious strings in slack space: {} found",
                        suspicious_strings.len()
                    ),
                    evidence: suspicious_strings
                        .iter()
                        .take(10)
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", "),
                    file_path: None,
                    inode: None,
                });
            }
        }
    }

    Ok(findings)
}

pub async fn analyze_unallocated_space(
    image: &str,
    offset: u64,
) -> Result<Vec<AntiForensicFinding>> {
    let offset_str = offset.to_string();

    let output = Command::new("blkls")
        .arg(image)
        .arg("-o")
        .arg(&offset_str)
        .arg("-s")
        .arg("unallocated")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    let mut findings = Vec::new();

    if let Ok(out) = output {
        if out.status.success() {
            let data = &out.stdout;
            let entropy = calculate_entropy(data);

            findings.push(AntiForensicFinding {
                technique: AntiForensicTechnique::UnallocatedSpace,
                severity: "info".to_string(),
                description: format!(
                    "Unallocated space analysis: {} bytes, entropy {:.2} bits/byte",
                    data.len(),
                    entropy
                ),
                evidence: format!("Size: {} bytes, Entropy: {:.2}", data.len(), entropy),
                file_path: None,
                inode: None,
            });

            if entropy > 7.8 {
                findings.push(AntiForensicFinding {
                    technique: AntiForensicTechnique::UnallocatedSpace,
                    severity: "high".to_string(),
                    description: "Very high entropy in unallocated space - possible data wiping or encrypted data".to_string(),
                    evidence: format!("Entropy: {:.2} bits/byte", entropy),
                    file_path: None,
                    inode: None,
                });
            }
        }
    }

    Ok(findings)
}

pub async fn detect_steganography(file_path: &str) -> Result<EntropyResult> {
    let data = tokio::fs::read(file_path).await?;
    let overall_entropy = calculate_entropy(&data);

    let block_size = 4096;
    let mut block_entropies = Vec::new();
    let mut offset = 0u64;

    for chunk in data.chunks(block_size) {
        let entropy = calculate_entropy(chunk);
        block_entropies.push(BlockEntropy {
            offset,
            size: chunk.len() as u64,
            entropy,
        });
        offset += chunk.len() as u64;
    }

    let high_entropy_blocks = block_entropies.iter().filter(|b| b.entropy > 7.9).count();

    let total_blocks = block_entropies.len();
    let high_ratio = if total_blocks > 0 {
        high_entropy_blocks as f64 / total_blocks as f64
    } else {
        0.0
    };

    let is_suspicious = overall_entropy > 7.9 && high_ratio > 0.5;
    let assessment = if is_suspicious {
        format!(
            "High entropy detected ({:.2} bits/byte). {} of {} blocks have entropy > 7.9. Possible steganographic content or encryption.",
            overall_entropy, high_entropy_blocks, total_blocks
        )
    } else {
        format!(
            "Entropy analysis normal ({:.2} bits/byte). No strong indicators of steganography.",
            overall_entropy
        )
    };

    Ok(EntropyResult {
        file_path: file_path.to_string(),
        overall_entropy,
        block_entropies,
        is_suspicious,
        assessment,
    })
}

pub async fn detect_data_wiping(image: &str, offset: u64) -> Result<Vec<AntiForensicFinding>> {
    let mut findings = Vec::new();

    let unallocated = analyze_unallocated_space(image, offset).await?;

    for finding in &unallocated {
        if finding.severity == "high" {
            findings.push(AntiForensicFinding {
                technique: AntiForensicTechnique::DataWiping,
                severity: "high".to_string(),
                description: format!("Possible data wiping detected: {}", finding.description),
                evidence: finding.evidence.clone(),
                file_path: None,
                inode: None,
            });
        }
    }

    Ok(findings)
}

pub async fn detect_log_clearing(log_dir: &str) -> Result<Vec<AntiForensicFinding>> {
    let mut findings = Vec::new();

    let dir_path = std::path::Path::new(log_dir);
    if !dir_path.exists() {
        return Ok(findings);
    }

    let mut entries = tokio::fs::read_dir(log_dir).await?;
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let metadata = tokio::fs::metadata(&path).await?;
        let size = metadata.len();

        if size == 0 {
            findings.push(AntiForensicFinding {
                technique: AntiForensicTechnique::LogClearing,
                severity: "high".to_string(),
                description: format!("Log file is empty (possibly cleared): {}", path.display()),
                evidence: "File size is 0 bytes".to_string(),
                file_path: Some(path.to_string_lossy().to_string()),
                inode: None,
            });
        }

        if let Some(ext) = path.extension() {
            if ext == "evtx" && size < 69632 {
                findings.push(AntiForensicFinding {
                    technique: AntiForensicTechnique::LogClearing,
                    severity: "medium".to_string(),
                    description: format!(
                        "EVTX file unusually small ({} bytes): {}",
                        size,
                        path.display()
                    ),
                    evidence: format!("Size: {} bytes (expected >= 69632)", size),
                    file_path: Some(path.to_string_lossy().to_string()),
                    inode: None,
                });
            }
        }
    }

    Ok(findings)
}

pub async fn full_anti_forensic_analysis(image: &str, offset: u64) -> Result<AntiForensicReport> {
    let timestomping = detect_timestomping(image, offset).await.unwrap_or_default();
    let ads_findings = detect_alternate_data_streams(image, offset)
        .await
        .unwrap_or_default();
    let file_slack = analyze_file_slack(image, offset).await.unwrap_or_default();
    let unallocated_analysis = analyze_unallocated_space(image, offset)
        .await
        .unwrap_or_default();
    let data_wiping = detect_data_wiping(image, offset).await.unwrap_or_default();

    let total_findings = timestomping.len()
        + ads_findings.len()
        + file_slack.len()
        + unallocated_analysis.len()
        + data_wiping.len();

    Ok(AntiForensicReport {
        timestomping,
        ads_findings,
        file_slack,
        unallocated_analysis,
        steganography: Vec::new(),
        data_wiping,
        log_clearing: Vec::new(),
        total_findings,
    })
}

fn calculate_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }

    let mut freq = [0u64; 256];
    for &byte in data {
        freq[byte as usize] += 1;
    }

    let len = data.len() as f64;
    let mut entropy = 0.0;

    for &count in &freq {
        if count > 0 {
            let p = count as f64 / len;
            entropy -= p * p.log2();
        }
    }

    entropy
}

fn extract_printable_strings(data: &[u8], min_length: usize) -> Vec<String> {
    let mut strings = Vec::new();
    let mut current = String::new();

    for &byte in data {
        if (0x20..=0x7E).contains(&byte) {
            current.push(byte as char);
        } else {
            if current.len() >= min_length {
                strings.push(current.clone());
            }
            current.clear();
        }
    }

    if current.len() >= min_length {
        strings.push(current);
    }

    strings
}
