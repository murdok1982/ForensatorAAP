use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareInfo {
    pub file_path: String,
    pub file_size: u64,
    pub file_type: Option<String>,
    pub endian: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareFileSystem {
    pub fs_type: String,
    pub offset: u64,
    pub size: u64,
    pub files: Vec<FirmwareFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareFile {
    pub path: String,
    pub size: u64,
    pub file_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareFinding {
    pub category: String,
    pub severity: String,
    pub description: String,
    pub location: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareAnalysisResult {
    pub firmware_info: FirmwareInfo,
    pub file_systems: Vec<FirmwareFileSystem>,
    pub strings_found: Vec<String>,
    pub credentials: Vec<String>,
    pub findings: Vec<FirmwareFinding>,
}

pub async fn analyze_firmware(
    firmware_path: &str,
    output_dir: &str,
) -> Result<FirmwareAnalysisResult> {
    let path = Path::new(firmware_path);
    let metadata = tokio::fs::metadata(path).await?;
    let file_size = metadata.len();

    let binwalk_result = run_binwalk(firmware_path, output_dir).await?;

    let file_type = detect_file_type(firmware_path).await?;

    let strings = extract_strings(firmware_path).await?;

    let credentials = search_credentials(&strings);

    let findings = analyze_findings(&strings, &binwalk_result);

    Ok(FirmwareAnalysisResult {
        firmware_info: FirmwareInfo {
            file_path: firmware_path.to_string(),
            file_size,
            file_type,
            endian: None,
        },
        file_systems: binwalk_result,
        strings_found: strings,
        credentials,
        findings,
    })
}

async fn run_binwalk(firmware_path: &str, output_dir: &str) -> Result<Vec<FirmwareFileSystem>> {
    let output = Command::new("binwalk")
        .arg("-e")
        .arg("-C")
        .arg(output_dir)
        .arg(firmware_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("binwalk failed: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut file_systems = Vec::new();

    for line in stdout.lines() {
        if line.contains("filesystem")
            || line.contains("Squashfs")
            || line.contains("cramfs")
            || line.contains("jffs2")
        {
            file_systems.push(FirmwareFileSystem {
                fs_type: line.trim().to_string(),
                offset: 0,
                size: 0,
                files: Vec::new(),
            });
        }
    }

    Ok(file_systems)
}

async fn detect_file_type(firmware_path: &str) -> Result<Option<String>> {
    let output = Command::new("file")
        .arg("-b")
        .arg(firmware_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    match output {
        Ok(out) => Ok(Some(
            String::from_utf8_lossy(&out.stdout).trim().to_string(),
        )),
        Err(_) => Ok(None),
    }
}

async fn extract_strings(firmware_path: &str) -> Result<Vec<String>> {
    let output = Command::new("strings")
        .arg("-n")
        .arg("8")
        .arg(firmware_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("strings failed: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.lines().take(10000).map(|s| s.to_string()).collect())
}

fn search_credentials(strings: &[String]) -> Vec<String> {
    let mut credentials = Vec::new();
    let patterns = [
        "password", "passwd", "admin", "root", "secret", "api_key", "token",
    ];

    for s in strings {
        let lower = s.to_lowercase();
        for pattern in &patterns {
            if lower.contains(pattern) && s.len() < 200 {
                credentials.push(s.clone());
                break;
            }
        }
    }

    credentials
}

fn analyze_findings(
    strings: &[String],
    file_systems: &[FirmwareFileSystem],
) -> Vec<FirmwareFinding> {
    let mut findings = Vec::new();

    let suspicious_patterns = [
        ("backdoor", "critical"),
        ("shell", "high"),
        ("telnet", "medium"),
        ("debug", "low"),
        ("test", "low"),
    ];

    for s in strings {
        let lower = s.to_lowercase();
        for (pattern, severity) in &suspicious_patterns {
            if lower.contains(pattern) && s.len() < 100 {
                findings.push(FirmwareFinding {
                    category: "String Analysis".to_string(),
                    severity: severity.to_string(),
                    description: format!("Suspicious string found: {}", s),
                    location: "firmware_binary".to_string(),
                });
                break;
            }
        }
    }

    for fs in file_systems {
        findings.push(FirmwareFinding {
            category: "File System".to_string(),
            severity: "info".to_string(),
            description: format!("File system detected: {}", fs.fs_type),
            location: format!("offset {}", fs.offset),
        });
    }

    findings
}
