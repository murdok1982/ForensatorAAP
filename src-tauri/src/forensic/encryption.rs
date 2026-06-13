use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EncryptionType {
    BitLocker,
    FileVault,
    LUKS,
    VeraCrypt,
    Unknown,
}

impl std::fmt::Display for EncryptionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EncryptionType::BitLocker => write!(f, "BitLocker"),
            EncryptionType::FileVault => write!(f, "FileVault"),
            EncryptionType::LUKS => write!(f, "LUKS"),
            EncryptionType::VeraCrypt => write!(f, "VeraCrypt"),
            EncryptionType::Unknown => write!(f, "Unknown"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionStatus {
    pub device: String,
    pub encryption_type: EncryptionType,
    pub is_encrypted: bool,
    pub status: String,
    pub details: EncryptionDetails,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionDetails {
    pub protection_status: Option<String>,
    pub encryption_method: Option<String>,
    pub cipher: Option<String>,
    pub volume_type: Option<String>,
    pub key_size: Option<u32>,
    pub conversion_status: Option<String>,
    pub percentage_encrypted: Option<f32>,
    pub lock_status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VeraCryptHeader {
    pub path: String,
    pub is_veracrypt: bool,
    pub volume_type: String,
    pub encryption_algo: Option<String>,
    pub header_size: u64,
}

pub async fn detect_encryption(device: &str) -> Result<EncryptionStatus> {
    if cfg!(target_os = "windows") {
        detect_bitlocker(device).await
    } else if cfg!(target_os = "macos") {
        detect_filevault(device).await
    } else if cfg!(target_os = "linux") {
        detect_luks(device).await
    } else {
        Err(ForensatorError::ExternalTool("OS no soportado para deteccion de cifrado".to_string()))
    }
}

pub async fn detect_bitlocker(drive_letter: &str) -> Result<EncryptionStatus> {
    let output = Command::new("manage-bde")
        .arg("-status")
        .arg(drive_letter)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    match output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            parse_bitlocker_status(drive_letter, &stdout)
        }
        Err(_) => {
            Ok(EncryptionStatus {
                device: drive_letter.to_string(),
                encryption_type: EncryptionType::BitLocker,
                is_encrypted: false,
                status: "manage-bde no disponible o drive no encontrado".to_string(),
                details: EncryptionDetails {
                    protection_status: None,
                    encryption_method: None,
                    cipher: None,
                    volume_type: None,
                    key_size: None,
                    conversion_status: None,
                    percentage_encrypted: None,
                    lock_status: None,
                },
            })
        }
    }
}

fn parse_bitlocker_status(device: &str, output: &str) -> Result<EncryptionStatus> {
    let mut is_encrypted = false;
    let mut protection_status = None;
    let mut encryption_method = None;
    let mut cipher = None;
    let mut conversion_status = None;
    let mut percentage_encrypted = None;

    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("Protection Status:") || trimmed.starts_with("Estado de proteccion:") {
            let val = extract_value(trimmed);
            is_encrypted = val.contains("On") || val.contains("Activada");
            protection_status = Some(val);
        } else if trimmed.starts_with("Encryption Method:") || trimmed.starts_with("Metodo de cifrado:") {
            encryption_method = Some(extract_value(trimmed));
        } else if trimmed.starts_with("Cipher:") || trimmed.starts_with("Cifrado:") {
            cipher = Some(extract_value(trimmed));
        } else if trimmed.starts_with("Conversion Status:") || trimmed.starts_with("Estado de conversion:") {
            conversion_status = Some(extract_value(trimmed));
        } else if trimmed.starts_with("Percentage Encrypted:") || trimmed.starts_with("Porcentaje cifrado:") {
            let val = extract_value(trimmed);
            percentage_encrypted = val.trim_end_matches('%').parse().ok();
        }
    }

    let status = if is_encrypted {
        "encrypted".to_string()
    } else {
        "not_encrypted".to_string()
    };

    Ok(EncryptionStatus {
        device: device.to_string(),
        encryption_type: EncryptionType::BitLocker,
        is_encrypted,
        status,
        details: EncryptionDetails {
            protection_status,
            encryption_method,
            cipher,
            volume_type: Some("OS".to_string()),
            key_size: None,
            conversion_status,
            percentage_encrypted,
            lock_status: None,
        },
    })
}

pub async fn detect_filevault(device: &str) -> Result<EncryptionStatus> {
    let output = Command::new("fdesetup")
        .arg("status")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    match output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let is_encrypted = stdout.contains("FileVault is On");

            let status = if is_encrypted {
                "encrypted".to_string()
            } else {
                "not_encrypted".to_string()
            };

            Ok(EncryptionStatus {
                device: device.to_string(),
                encryption_type: EncryptionType::FileVault,
                is_encrypted,
                status,
                details: EncryptionDetails {
                    protection_status: Some(stdout.trim().to_string()),
                    encryption_method: Some("AES-XTS".to_string()),
                    cipher: Some("AES-128".to_string()),
                    volume_type: Some("APFS".to_string()),
                    key_size: Some(128),
                    conversion_status: None,
                    percentage_encrypted: if is_encrypted { Some(100.0) } else { Some(0.0) },
                    lock_status: None,
                },
            })
        }
        Err(_) => {
            Ok(EncryptionStatus {
                device: device.to_string(),
                encryption_type: EncryptionType::FileVault,
                is_encrypted: false,
                status: "fdesetup no disponible".to_string(),
                details: EncryptionDetails {
                    protection_status: None,
                    encryption_method: None,
                    cipher: None,
                    volume_type: None,
                    key_size: None,
                    conversion_status: None,
                    percentage_encrypted: None,
                    lock_status: None,
                },
            })
        }
    }
}

pub async fn detect_luks(device: &str) -> Result<EncryptionStatus> {
    let output = Command::new("cryptsetup")
        .arg("luksDump")
        .arg(device)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    match output {
        Ok(out) => {
            if !out.status.success() {
                return Ok(EncryptionStatus {
                    device: device.to_string(),
                    encryption_type: EncryptionType::LUKS,
                    is_encrypted: false,
                    status: "No es un dispositivo LUKS".to_string(),
                    details: EncryptionDetails {
                        protection_status: None,
                        encryption_method: None,
                        cipher: None,
                        volume_type: None,
                        key_size: None,
                        conversion_status: None,
                        percentage_encrypted: None,
                        lock_status: None,
                    },
                });
            }

            let stdout = String::from_utf8_lossy(&out.stdout);
            parse_luks_dump(device, &stdout)
        }
        Err(_) => {
            Ok(EncryptionStatus {
                device: device.to_string(),
                encryption_type: EncryptionType::LUKS,
                is_encrypted: false,
                status: "cryptsetup no disponible".to_string(),
                details: EncryptionDetails {
                    protection_status: None,
                    encryption_method: None,
                    cipher: None,
                    volume_type: None,
                    key_size: None,
                    conversion_status: None,
                    percentage_encrypted: None,
                    lock_status: None,
                },
            })
        }
    }
}

fn parse_luks_dump(device: &str, output: &str) -> Result<EncryptionStatus> {
    let mut cipher = None;
    let mut key_size: Option<u32> = None;
    let mut volume_type = None;

    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("Cipher name:") || trimmed.starts_with("Cipher:") {
            cipher = Some(extract_value(trimmed));
        } else if trimmed.starts_with("Cipher mode:") {
            if let Some(ref mut c) = cipher {
                let mode = extract_value(trimmed);
                *c = format!("{}-{}", c, mode);
            }
        } else if trimmed.starts_with("Cipher key:") {
            key_size = extract_value(trimmed)
                .split_whitespace()
                .next()
                .and_then(|s| s.parse().ok());
        } else if trimmed.starts_with("Type:") || trimmed.starts_with("Version:") {
            volume_type = Some(extract_value(trimmed));
        }
    }

    Ok(EncryptionStatus {
        device: device.to_string(),
        encryption_type: EncryptionType::LUKS,
        is_encrypted: true,
        status: "encrypted".to_string(),
        details: EncryptionDetails {
            protection_status: Some("LUKS encrypted".to_string()),
            encryption_method: Some("dm-crypt".to_string()),
            cipher,
            volume_type,
            key_size,
            conversion_status: None,
            percentage_encrypted: Some(100.0),
            lock_status: None,
        },
    })
}

pub async fn detect_veracrypt(volume_path: &str) -> Result<VeraCryptHeader> {
    let mut file = tokio::fs::File::open(volume_path).await?;
    let mut header = vec![0u8; 512];

    use tokio::io::AsyncReadExt;
    let bytes_read = file.read(&mut header).await?;

    if bytes_read < 512 {
        return Ok(VeraCryptHeader {
            path: volume_path.to_string(),
            is_veracrypt: false,
            volume_type: "none".to_string(),
            encryption_algo: None,
            header_size: bytes_read as u64,
        });
    }

    let is_veracrypt = detect_veracrypt_signature(&header);

    Ok(VeraCryptHeader {
        path: volume_path.to_string(),
        is_veracrypt,
        volume_type: if is_veracrypt { "standard".to_string() } else { "none".to_string() },
        encryption_algo: None,
        header_size: 512,
    })
}

fn detect_veracrypt_signature(header: &[u8]) -> bool {
    if header.len() < 64 {
        return false;
    }

    let salt = &header[0..64];
    let all_zero = salt.iter().all(|&b| b == 0);
    if all_zero {
        return false;
    }

    let all_ff = salt.iter().all(|&b| b == 0xFF);
    if all_ff {
        return false;
    }

    true
}

pub async fn detect_all_encryption(devices: &[String]) -> Result<Vec<EncryptionStatus>> {
    let mut results = Vec::new();

    for device in devices {
        let status = detect_encryption(device).await?;
        results.push(status);
    }

    Ok(results)
}

fn extract_value(line: &str) -> String {
    if let Some(colon_idx) = line.find(':') {
        line[colon_idx + 1..].trim().to_string()
    } else {
        line.trim().to_string()
    }
}
