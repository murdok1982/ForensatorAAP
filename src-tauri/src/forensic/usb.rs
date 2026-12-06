use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum USBDeviceType {
    MassStorage,
    Mobile,
    SIMReader,
    Other,
}

impl std::fmt::Display for USBDeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            USBDeviceType::MassStorage => write!(f, "MassStorage"),
            USBDeviceType::Mobile => write!(f, "Mobile"),
            USBDeviceType::SIMReader => write!(f, "SIMReader"),
            USBDeviceType::Other => write!(f, "Other"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct USBDevice {
    pub id: String,
    pub name: String,
    pub device_type: USBDeviceType,
    pub vendor_id: String,
    pub product_id: String,
    pub serial_number: String,
    pub capacity_bytes: Option<u64>,
    pub mount_point: Option<String>,
    pub device_path: String,
}

pub async fn detect_usb_devices() -> Result<Vec<USBDevice>> {
    if cfg!(target_os = "windows") {
        detect_usb_windows().await
    } else if cfg!(target_os = "linux") {
        detect_usb_linux().await
    } else if cfg!(target_os = "macos") {
        detect_usb_macos().await
    } else {
        Err(ForensatorError::ExternalTool(
            "Sistema operativo no soportado para deteccion USB".to_string(),
        ))
    }
}

async fn detect_usb_windows() -> Result<Vec<USBDevice>> {
    let mut devices = Vec::new();

    let hub_output = Command::new("wmic")
        .args([
            "path",
            "Win32_USBHub",
            "get",
            "DeviceID,Name,Status",
            "/format:csv",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    if let Ok(output) = hub_output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        devices.extend(parse_wmic_usb_hub(&stdout));
    }

    let disk_output = Command::new("wmic")
        .args([
            "path",
            "Win32_DiskDrive",
            "where",
            "InterfaceType='USB'",
            "get",
            "Model,SerialNumber,Size,DeviceID",
            "/format:csv",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    if let Ok(output) = disk_output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        devices.extend(parse_wmic_disk_drive(&stdout));
    }

    Ok(devices)
}

fn parse_wmic_usb_hub(output: &str) -> Vec<USBDevice> {
    let mut devices = Vec::new();
    let mut headers: Vec<&str> = Vec::new();
    let mut header_parsed = false;

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if !header_parsed {
            headers = trimmed.split(',').collect();
            header_parsed = true;
            continue;
        }

        let fields: Vec<&str> = trimmed.split(',').collect();
        if fields.len() < headers.len() {
            continue;
        }

        let mut device_id_field = "";
        let mut name_field = "";

        for (i, header) in headers.iter().enumerate() {
            match header.trim().to_lowercase().as_str() {
                "deviceid" => device_id_field = fields[i].trim(),
                "name" => name_field = fields[i].trim(),
                _ => {}
            }
        }

        let (vendor_id, product_id) = extract_vid_pid(device_id_field);

        let device_type = classify_usb_device(name_field, device_id_field);

        devices.push(USBDevice {
            id: device_id_field.to_string(),
            name: name_field.to_string(),
            device_type,
            vendor_id,
            product_id,
            serial_number: String::new(),
            capacity_bytes: None,
            mount_point: None,
            device_path: device_id_field.to_string(),
        });
    }

    devices
}

fn parse_wmic_disk_drive(output: &str) -> Vec<USBDevice> {
    let mut devices = Vec::new();
    let mut headers: Vec<&str> = Vec::new();
    let mut header_parsed = false;

    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if !header_parsed {
            headers = trimmed.split(',').collect();
            header_parsed = true;
            continue;
        }

        let fields: Vec<&str> = trimmed.split(',').collect();
        if fields.len() < headers.len() {
            continue;
        }

        let mut model = "";
        let mut serial = "";
        let mut size_str = "";
        let mut dev_id = "";

        for (i, header) in headers.iter().enumerate() {
            match header.trim().to_lowercase().as_str() {
                "model" => model = fields[i].trim(),
                "serialnumber" => serial = fields[i].trim(),
                "size" => size_str = fields[i].trim(),
                "deviceid" => dev_id = fields[i].trim(),
                _ => {}
            }
        }

        let capacity: Option<u64> = size_str.parse().ok();

        devices.push(USBDevice {
            id: dev_id.to_string(),
            name: model.to_string(),
            device_type: USBDeviceType::MassStorage,
            vendor_id: String::new(),
            product_id: String::new(),
            serial_number: serial.to_string(),
            capacity_bytes: capacity,
            mount_point: None,
            device_path: dev_id.to_string(),
        });
    }

    devices
}

fn extract_vid_pid(device_id: &str) -> (String, String) {
    let vid_re = regex::Regex::new(r"VID_([0-9A-Fa-f]{4})").ok();
    let pid_re = regex::Regex::new(r"PID_([0-9A-Fa-f]{4})").ok();

    let vendor_id = vid_re
        .as_ref()
        .and_then(|re| re.captures(device_id))
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();

    let product_id = pid_re
        .as_ref()
        .and_then(|re| re.captures(device_id))
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();

    (vendor_id, product_id)
}

fn classify_usb_device(name: &str, device_id: &str) -> USBDeviceType {
    let combined = format!("{} {}", name, device_id).to_lowercase();

    if combined.contains("mass storage")
        || combined.contains("usb storage")
        || combined.contains("disk")
        || combined.contains("flash")
    {
        return USBDeviceType::MassStorage;
    }

    if combined.contains("mtp")
        || combined.contains("ptp")
        || combined.contains("android")
        || combined.contains("iphone")
        || combined.contains("ipad")
        || combined.contains("phone")
    {
        return USBDeviceType::Mobile;
    }

    if combined.contains("sim") || combined.contains("smart card") || combined.contains("reader") {
        return USBDeviceType::SIMReader;
    }

    USBDeviceType::Other
}

async fn detect_usb_linux() -> Result<Vec<USBDevice>> {
    let mut devices = Vec::new();

    let lsusb_output = Command::new("lsusb")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    if let Ok(output) = lsusb_output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        devices.extend(parse_lsusb(&stdout));
    }

    let lsblk_output = Command::new("lsblk")
        .args([
            "-o",
            "NAME,SIZE,TYPE,MOUNTPOINT,MODEL,SERIAL",
            "-n",
            "-b",
            "-p",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    if let Ok(output) = lsblk_output {
        let stdout = String::from_utf8_lossy(&output.stdout);
        devices.extend(parse_lsblk_usb(&stdout));
    }

    Ok(devices)
}

fn parse_lsusb(output: &str) -> Vec<USBDevice> {
    let mut devices = Vec::new();
    let re = regex::Regex::new(
        r"Bus\s+(\d+)\s+Device\s+(\d+):\s+ID\s+([0-9a-fA-F]{4}):([0-9a-fA-F]{4})\s+(.*)",
    )
    .ok();

    if let Some(re) = re {
        for line in output.lines() {
            if let Some(caps) = re.captures(line.trim()) {
                let bus = caps.get(1).map(|m| m.as_str()).unwrap_or("0");
                let dev = caps.get(2).map(|m| m.as_str()).unwrap_or("0");
                let vid = caps.get(3).map(|m| m.as_str()).unwrap_or("");
                let pid = caps.get(4).map(|m| m.as_str()).unwrap_or("");
                let name = caps.get(5).map(|m| m.as_str().trim()).unwrap_or("Unknown");

                let device_type = classify_usb_device(name, "");
                let device_path = format!("/dev/bus/usb/{}/{}", bus, dev);

                devices.push(USBDevice {
                    id: format!("{}:{}", vid, pid),
                    name: name.to_string(),
                    device_type,
                    vendor_id: vid.to_string(),
                    product_id: pid.to_string(),
                    serial_number: String::new(),
                    capacity_bytes: None,
                    mount_point: None,
                    device_path,
                });
            }
        }
    }

    devices
}

fn parse_lsblk_usb(output: &str) -> Vec<USBDevice> {
    let mut devices = Vec::new();

    for line in output.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 3 {
            continue;
        }

        let name = fields[0];
        let size_str = fields.get(1).unwrap_or(&"0");
        let dev_type = fields.get(2).unwrap_or(&"");

        if *dev_type != "disk" {
            continue;
        }

        let model = fields.get(4).copied().unwrap_or("");
        let serial = fields.get(5).copied().unwrap_or("");
        let size: Option<u64> = size_str.parse().ok();
        let mount = fields.get(3).and_then(|m| {
            if m.is_empty() {
                None
            } else {
                Some(m.to_string())
            }
        });

        devices.push(USBDevice {
            id: name.to_string(),
            name: model.to_string(),
            device_type: USBDeviceType::MassStorage,
            vendor_id: String::new(),
            product_id: String::new(),
            serial_number: serial.to_string(),
            capacity_bytes: size,
            mount_point: mount,
            device_path: name.to_string(),
        });
    }

    devices
}

async fn detect_usb_macos() -> Result<Vec<USBDevice>> {
    let output = Command::new("system_profiler")
        .arg("SPUSBDataType")
        .arg("-json")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    let mut devices = Vec::new();

    if let Ok(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        devices.extend(parse_system_profiler_usb(&stdout));
    }

    let diskutil_output = Command::new("diskutil")
        .arg("list")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    if let Ok(out) = diskutil_output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        devices.extend(parse_diskutil_list(&stdout));
    }

    Ok(devices)
}

fn parse_system_profiler_usb(output: &str) -> Vec<USBDevice> {
    let mut devices = Vec::new();

    let value: serde_json::Value = match serde_json::from_str(output) {
        Ok(v) => v,
        Err(_) => return devices,
    };

    let spusb = match value
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|obj| obj.get("SPUSBDataType"))
        .and_then(|v| v.as_array())
    {
        Some(items) => items,
        None => return devices,
    };

    for item in spusb {
        parse_usb_tree(item, &mut devices);
    }

    devices
}

fn parse_usb_tree(item: &serde_json::Value, devices: &mut Vec<USBDevice>) {
    let name = item
        .get("_name")
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown")
        .to_string();

    let vendor_id = item
        .get("vendor_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let product_id = item
        .get("product_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let serial = item
        .get("serial_num")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let device_type = classify_usb_device(&name, "");

    devices.push(USBDevice {
        id: format!("{}:{}", vendor_id, product_id),
        name,
        device_type,
        vendor_id,
        product_id,
        serial_number: serial,
        capacity_bytes: None,
        mount_point: None,
        device_path: String::new(),
    });

    if let Some(items_arr) = item.get("_items").and_then(|v| v.as_array()) {
        for sub_item in items_arr {
            parse_usb_tree(sub_item, devices);
        }
    }
}

fn parse_diskutil_list(output: &str) -> Vec<USBDevice> {
    let mut devices = Vec::new();
    let re = regex::Regex::new(r"(/dev/disk\d+)").ok();

    if let Some(re) = re {
        for line in output.lines() {
            if let Some(caps) = re.captures(line) {
                let dev_path = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                if !dev_path.is_empty() {
                    devices.push(USBDevice {
                        id: dev_path.to_string(),
                        name: line.trim().to_string(),
                        device_type: USBDeviceType::MassStorage,
                        vendor_id: String::new(),
                        product_id: String::new(),
                        serial_number: String::new(),
                        capacity_bytes: None,
                        mount_point: None,
                        device_path: dev_path.to_string(),
                    });
                }
            }
        }
    }

    devices
}
