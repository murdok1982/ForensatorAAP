use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MobileDevice {
    pub id: String,
    pub name: String,
    pub device_type: String,
    pub os_version: Option<String>,
    pub serial: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionResult {
    pub device_id: String,
    pub extraction_type: String,
    pub output_path: String,
    pub items_extracted: usize,
    pub categories: Vec<String>,
}

pub async fn detect_android_devices() -> Result<Vec<MobileDevice>> {
    let output = Command::new("adb")
        .arg("devices")
        .arg("-l")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("adb failed: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut devices = Vec::new();

    for line in stdout.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 && parts[1] == "device" {
            let device_id = parts[0].to_string();
            let model = parts
                .iter()
                .find(|p| p.starts_with("model:"))
                .map(|p| p.trim_start_matches("model:").to_string())
                .unwrap_or_else(|| "Unknown".to_string());

            devices.push(MobileDevice {
                id: device_id,
                name: model,
                device_type: "android".to_string(),
                os_version: None,
                serial: None,
            });
        }
    }

    Ok(devices)
}

pub async fn detect_ios_devices() -> Result<Vec<MobileDevice>> {
    let output = Command::new("idevice_id")
        .arg("-l")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("idevice_id failed: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut devices = Vec::new();

    for line in stdout.lines() {
        let udid = line.trim().to_string();
        if !udid.is_empty() {
            let name = get_ios_device_name(&udid)
                .await
                .unwrap_or_else(|_| "iOS Device".to_string());

            devices.push(MobileDevice {
                id: udid.clone(),
                name,
                device_type: "ios".to_string(),
                os_version: None,
                serial: Some(udid),
            });
        }
    }

    Ok(devices)
}

async fn get_ios_device_name(udid: &str) -> Result<String> {
    let output = Command::new("ideviceinfo")
        .arg("-u")
        .arg(udid)
        .arg("-k")
        .arg("DeviceName")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("ideviceinfo failed: {}", e)))?;

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub async fn extract_android_data(
    device_id: &str,
    output_dir: &str,
    categories: &[&str],
) -> Result<ExtractionResult> {
    let mut items_extracted = 0;
    let mut extracted_categories = Vec::new();

    for category in categories {
        match *category {
            "sms" => {
                extract_android_sms(device_id, output_dir).await?;
                extracted_categories.push("sms".to_string());
                items_extracted += 1;
            }
            "contacts" => {
                extract_android_contacts(device_id, output_dir).await?;
                extracted_categories.push("contacts".to_string());
                items_extracted += 1;
            }
            "calls" => {
                extract_android_calls(device_id, output_dir).await?;
                extracted_categories.push("calls".to_string());
                items_extracted += 1;
            }
            "photos" => {
                extract_android_photos(device_id, output_dir).await?;
                extracted_categories.push("photos".to_string());
                items_extracted += 1;
            }
            "apps" => {
                extract_android_apps(device_id, output_dir).await?;
                extracted_categories.push("apps".to_string());
                items_extracted += 1;
            }
            _ => {}
        }
    }

    Ok(ExtractionResult {
        device_id: device_id.to_string(),
        extraction_type: "adb".to_string(),
        output_path: output_dir.to_string(),
        items_extracted,
        categories: extracted_categories,
    })
}

async fn extract_android_sms(device_id: &str, output_dir: &str) -> Result<()> {
    let output = Command::new("adb")
        .arg("-s")
        .arg(device_id)
        .arg("shell")
        .arg("content")
        .arg("query")
        .arg("--uri")
        .arg("content://sms/")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("adb sms extraction failed: {}", e)))?;

    let sms_path = format!("{}/sms_dump.txt", output_dir);
    tokio::fs::write(&sms_path, &output.stdout).await?;

    Ok(())
}

async fn extract_android_contacts(device_id: &str, output_dir: &str) -> Result<()> {
    let output = Command::new("adb")
        .arg("-s")
        .arg(device_id)
        .arg("shell")
        .arg("content")
        .arg("query")
        .arg("--uri")
        .arg("content://contacts/phones/")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| {
            ForensatorError::ExternalTool(format!("adb contacts extraction failed: {}", e))
        })?;

    let contacts_path = format!("{}/contacts_dump.txt", output_dir);
    tokio::fs::write(&contacts_path, &output.stdout).await?;

    Ok(())
}

async fn extract_android_calls(device_id: &str, output_dir: &str) -> Result<()> {
    let output = Command::new("adb")
        .arg("-s")
        .arg(device_id)
        .arg("shell")
        .arg("content")
        .arg("query")
        .arg("--uri")
        .arg("content://call_log/calls/")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| {
            ForensatorError::ExternalTool(format!("adb calls extraction failed: {}", e))
        })?;

    let calls_path = format!("{}/calls_dump.txt", output_dir);
    tokio::fs::write(&calls_path, &output.stdout).await?;

    Ok(())
}

async fn extract_android_photos(device_id: &str, output_dir: &str) -> Result<()> {
    let photos_dir = format!("{}/photos", output_dir);
    tokio::fs::create_dir_all(&photos_dir).await?;

    let output = Command::new("adb")
        .arg("-s")
        .arg(device_id)
        .arg("pull")
        .arg("/sdcard/DCIM/")
        .arg(&photos_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| {
            ForensatorError::ExternalTool(format!("adb photos extraction failed: {}", e))
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "adb pull error: {}",
            stderr
        )));
    }

    Ok(())
}

async fn extract_android_apps(device_id: &str, output_dir: &str) -> Result<()> {
    let output = Command::new("adb")
        .arg("-s")
        .arg(device_id)
        .arg("shell")
        .arg("pm")
        .arg("list")
        .arg("packages")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("adb apps extraction failed: {}", e)))?;

    let apps_path = format!("{}/apps_list.txt", output_dir);
    tokio::fs::write(&apps_path, &output.stdout).await?;

    Ok(())
}

pub async fn extract_ios_data(udid: &str, output_dir: &str) -> Result<ExtractionResult> {
    let backup_dir = format!("{}/ios_backup", output_dir);
    tokio::fs::create_dir_all(&backup_dir).await?;

    let output = Command::new("idevicebackup2")
        .arg("-u")
        .arg(udid)
        .arg("backup")
        .arg(&backup_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("iOS backup failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "iOS backup error: {}",
            stderr
        )));
    }

    Ok(ExtractionResult {
        device_id: udid.to_string(),
        extraction_type: "idevicebackup2".to_string(),
        output_path: backup_dir,
        items_extracted: 1,
        categories: vec!["full_backup".to_string()],
    })
}
