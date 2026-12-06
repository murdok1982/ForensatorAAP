use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

use crate::error::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryValue {
    pub key_path: String,
    pub value_name: String,
    pub value_type: String,
    pub value_data: String,
    pub last_write: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrefetchEntry {
    pub executable_name: String,
    pub run_count: u32,
    pub last_run: Option<String>,
    pub run_times: Vec<String>,
    pub files_accessed: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvtxEvent {
    pub event_id: u32,
    pub timestamp: String,
    pub level: String,
    pub provider: String,
    pub channel: String,
    pub computer: String,
    pub event_data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LnkFile {
    pub path: String,
    pub target_path: String,
    pub arguments: Option<String>,
    pub working_dir: Option<String>,
    pub creation_time: Option<String>,
    pub access_time: Option<String>,
    pub write_time: Option<String>,
    pub file_size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShellbagEntry {
    pub path: String,
    pub modified: Option<String>,
    pub accessed: Option<String>,
    pub created: Option<String>,
    pub mru_index: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbDeviceHistory {
    pub device_name: String,
    pub vendor_id: String,
    pub product_id: String,
    pub serial_number: String,
    pub first_install: Option<String>,
    pub last_arrival: Option<String>,
    pub last_removal: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BashHistoryEntry {
    pub command: String,
    pub line_number: u32,
    pub timestamp: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CronJob {
    pub schedule: String,
    pub command: String,
    pub user: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OSDetectionResult {
    pub os_type: String,
    pub registry_entries: Vec<RegistryValue>,
    pub prefetch_entries: Vec<PrefetchEntry>,
    pub event_log_entries: Vec<EvtxEvent>,
    pub lnk_files: Vec<LnkFile>,
    pub shellbags: Vec<ShellbagEntry>,
    pub usb_history: Vec<UsbDeviceHistory>,
    pub bash_history: Vec<BashHistoryEntry>,
    pub cron_jobs: Vec<CronJob>,
}

pub async fn analyze_windows_registry(system_root: &str) -> Result<Vec<RegistryValue>> {
    let mut entries = Vec::new();

    let usbstor_entries = extract_usbstor_registry(system_root).await?;
    entries.extend(usbstor_entries);

    let run_entries = extract_run_registry(system_root).await?;
    entries.extend(run_entries);

    let shimcache_entries = extract_shimcache(system_root).await?;
    entries.extend(shimcache_entries);

    Ok(entries)
}

async fn extract_usbstor_registry(system_root: &str) -> Result<Vec<RegistryValue>> {
    let system_hive = format!("{}/Windows/System32/config/SYSTEM", system_root);
    let mut entries = Vec::new();

    if !std::path::Path::new(&system_hive).exists() {
        return Ok(entries);
    }

    let output = Command::new("hivexregedit")
        .arg("--export")
        .arg(&system_hive)
        .arg("\\\\ControlSet001\\\\Enum\\\\USBSTOR")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    if let Ok(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        for line in stdout.lines() {
            let trimmed = line.trim();
            if trimmed.contains('=') && !trimmed.starts_with('[') && !trimmed.starts_with(';') {
                let parts: Vec<&str> = trimmed.splitn(2, '=').collect();
                if parts.len() == 2 {
                    entries.push(RegistryValue {
                        key_path: "HKLM\\SYSTEM\\ControlSet001\\Enum\\USBSTOR".to_string(),
                        value_name: parts[0].trim().to_string(),
                        value_type: "REG_SZ".to_string(),
                        value_data: parts[1].trim().to_string(),
                        last_write: None,
                    });
                }
            }
        }
    }

    Ok(entries)
}

async fn extract_run_registry(system_root: &str) -> Result<Vec<RegistryValue>> {
    let software_hive = format!("{}/Windows/System32/config/SOFTWARE", system_root);
    let mut entries = Vec::new();

    if !std::path::Path::new(&software_hive).exists() {
        return Ok(entries);
    }

    let run_paths = [
        "HKLM\\\\SOFTWARE\\\\Microsoft\\\\Windows\\\\CurrentVersion\\\\Run",
        "HKLM\\\\SOFTWARE\\\\Microsoft\\\\Windows\\\\CurrentVersion\\\\RunOnce",
    ];

    for run_path in &run_paths {
        let output = Command::new("hivexregedit")
            .arg("--export")
            .arg(&software_hive)
            .arg(run_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await;

        if let Ok(out) = output {
            let stdout = String::from_utf8_lossy(&out.stdout);
            for line in stdout.lines() {
                let trimmed = line.trim();
                if trimmed.contains('=') && !trimmed.starts_with('[') && !trimmed.starts_with(';') {
                    let parts: Vec<&str> = trimmed.splitn(2, '=').collect();
                    if parts.len() == 2 {
                        entries.push(RegistryValue {
                            key_path: run_path.replace("\\\\", "\\"),
                            value_name: parts[0].trim().to_string(),
                            value_type: "REG_SZ".to_string(),
                            value_data: parts[1].trim().to_string(),
                            last_write: None,
                        });
                    }
                }
            }
        }
    }

    Ok(entries)
}

async fn extract_shimcache(system_root: &str) -> Result<Vec<RegistryValue>> {
    let system_hive = format!("{}/Windows/System32/config/SYSTEM", system_root);
    let mut entries = Vec::new();

    if !std::path::Path::new(&system_hive).exists() {
        return Ok(entries);
    }

    let output = Command::new("hivexregedit")
        .arg("--export")
        .arg(&system_hive)
        .arg("\\\\ControlSet001\\\\Control\\\\Session Manager\\\\AppCompatCache")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    if let Ok(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        entries.push(RegistryValue {
            key_path: "HKLM\\SYSTEM\\ControlSet001\\Control\\Session Manager\\AppCompatCache"
                .to_string(),
            value_name: "AppCompatCache".to_string(),
            value_type: "REG_BINARY".to_string(),
            value_data: format!("{} bytes", stdout.len()),
            last_write: None,
        });
    }

    Ok(entries)
}

pub async fn analyze_prefetch_files(prefetch_dir: &str) -> Result<Vec<PrefetchEntry>> {
    let mut entries = Vec::new();
    let dir_path = std::path::Path::new(prefetch_dir);

    if !dir_path.exists() {
        return Ok(entries);
    }

    let mut dir_entries = tokio::fs::read_dir(prefetch_dir).await?;
    while let Some(entry) = dir_entries.next_entry().await? {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "pf") {
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            let exe_name = name.rsplit('-').next().unwrap_or(&name).to_string();
            let _metadata = tokio::fs::metadata(&path).await?;

            entries.push(PrefetchEntry {
                executable_name: exe_name,
                run_count: 0,
                last_run: None,
                run_times: Vec::new(),
                files_accessed: Vec::new(),
            });
        }
    }

    Ok(entries)
}

pub async fn parse_evtx_files(evtx_dir: &str) -> Result<Vec<EvtxEvent>> {
    let mut events = Vec::new();
    let dir_path = std::path::Path::new(evtx_dir);

    if !dir_path.exists() {
        return Ok(events);
    }

    let mut dir_entries = tokio::fs::read_dir(evtx_dir).await?;
    while let Some(entry) = dir_entries.next_entry().await? {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "evtx") {
            let file_events = parse_single_evtx(&path.to_string_lossy()).await?;
            events.extend(file_events);
        }
    }

    events.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    Ok(events)
}

async fn parse_single_evtx(file_path: &str) -> Result<Vec<EvtxEvent>> {
    let mut events = Vec::new();

    let output = Command::new("evtxdump")
        .arg(file_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    if let Ok(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        let mut current_event_id: u32 = 0;
        let mut current_timestamp = String::new();
        let mut current_provider = String::new();
        let mut current_channel = String::new();
        let mut current_computer = String::new();
        let mut current_data = String::new();

        for line in stdout.lines() {
            let trimmed = line.trim();

            if trimmed.starts_with("EventID:") || trimmed.contains("EventID=") {
                if let Some(val) = extract_value_after(trimmed, "EventID") {
                    current_event_id = val.parse().unwrap_or(0);
                }
            } else if trimmed.starts_with("TimeCreated") || trimmed.contains("TimeCreated") {
                current_timestamp = extract_value_after(trimmed, "TimeCreated").unwrap_or_default();
            } else if trimmed.contains("Provider Name") {
                current_provider = extract_value_after(trimmed, "Name").unwrap_or_default();
            } else if trimmed.contains("Channel") {
                current_channel = extract_value_after(trimmed, "Channel").unwrap_or_default();
            } else if trimmed.contains("Computer") {
                current_computer = extract_value_after(trimmed, "Computer").unwrap_or_default();
            }

            if trimmed == "</Event>" || trimmed.starts_with("System ") && current_event_id > 0 {
                events.push(EvtxEvent {
                    event_id: current_event_id,
                    timestamp: current_timestamp.clone(),
                    level: "Information".to_string(),
                    provider: current_provider.clone(),
                    channel: current_channel.clone(),
                    computer: current_computer.clone(),
                    event_data: current_data.clone(),
                });
                current_event_id = 0;
                current_data.clear();
            }
        }
    }

    Ok(events)
}

fn extract_value_after(line: &str, key: &str) -> Option<String> {
    let idx = line.find(key)?;
    let after_key = &line[idx + key.len()..];
    let after_key = after_key.trim_start_matches([':', '=', ' ']);

    let value = if let Some(inner) = after_key.strip_prefix('"') {
        let end = inner.find('"').unwrap_or(inner.len());
        inner[..end].to_string()
    } else {
        after_key
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_string()
    };

    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

pub async fn parse_lnk_files(directory: &str) -> Result<Vec<LnkFile>> {
    let mut lnk_files = Vec::new();
    let dir_path = std::path::Path::new(directory);

    if !dir_path.exists() {
        return Ok(lnk_files);
    }

    let mut dir_entries = tokio::fs::read_dir(directory).await?;
    while let Some(entry) = dir_entries.next_entry().await? {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "lnk") {
            let metadata = tokio::fs::metadata(&path).await?;
            lnk_files.push(LnkFile {
                path: path.to_string_lossy().to_string(),
                target_path: String::new(),
                arguments: None,
                working_dir: None,
                creation_time: None,
                access_time: None,
                write_time: None,
                file_size: metadata.len(),
            });
        }
    }

    Ok(lnk_files)
}

pub async fn parse_shellbags(directory: &str) -> Result<Vec<ShellbagEntry>> {
    let mut shellbags = Vec::new();

    let output = Command::new("shellbags")
        .arg(directory)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    if let Ok(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        for line in stdout.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 2 {
                shellbags.push(ShellbagEntry {
                    path: parts[0].to_string(),
                    modified: parts.get(1).map(|s| s.to_string()),
                    accessed: parts.get(2).map(|s| s.to_string()),
                    created: parts.get(3).map(|s| s.to_string()),
                    mru_index: parts.get(4).and_then(|s| s.parse().ok()),
                });
            }
        }
    }

    Ok(shellbags)
}

pub async fn analyze_linux_artifacts(root_path: &str) -> Result<Vec<BashHistoryEntry>> {
    let mut entries = Vec::new();

    let history_paths = [
        format!("{}/root/.bash_history", root_path),
        format!("{}/root/.zsh_history", root_path),
    ];

    for home_dir in find_user_dirs(root_path).await {
        entries.extend(parse_bash_history(&format!("{}/.bash_history", home_dir)).await?);
        entries.extend(parse_bash_history(&format!("{}/.zsh_history", home_dir)).await?);
    }

    for path in &history_paths {
        entries.extend(parse_bash_history(path).await?);
    }

    Ok(entries)
}

async fn find_user_dirs(root_path: &str) -> Vec<String> {
    let mut dirs = Vec::new();
    let home = format!("{}/home", root_path);

    if let Ok(mut entries) = tokio::fs::read_dir(&home).await {
        while let Ok(Some(entry)) = entries.next_entry().await {
            if entry.metadata().await.map(|m| m.is_dir()).unwrap_or(false) {
                dirs.push(entry.path().to_string_lossy().to_string());
            }
        }
    }

    dirs
}

async fn parse_bash_history(path: &str) -> Result<Vec<BashHistoryEntry>> {
    let mut entries = Vec::new();

    if !std::path::Path::new(path).exists() {
        return Ok(entries);
    }

    let content = tokio::fs::read_to_string(path).await?;
    let mut current_timestamp: Option<String> = None;

    for (index, line) in content.lines().enumerate() {
        let line_num = index as u32 + 1;

        if line.starts_with("#") && line.len() > 1 {
            if let Ok(epoch) = line[1..].parse::<i64>() {
                current_timestamp =
                    chrono::DateTime::from_timestamp(epoch, 0).map(|dt| dt.to_rfc3339());
            }
            continue;
        }

        if !line.is_empty() {
            entries.push(BashHistoryEntry {
                command: line.to_string(),
                line_number: line_num,
                timestamp: current_timestamp.take(),
            });
        }
    }

    Ok(entries)
}

pub async fn analyze_cron_jobs(root_path: &str) -> Result<Vec<CronJob>> {
    let mut jobs = Vec::new();

    let crontab_path = format!("{}/etc/crontab", root_path);
    if std::path::Path::new(&crontab_path).exists() {
        let content = tokio::fs::read_to_string(&crontab_path).await?;
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 7 {
                jobs.push(CronJob {
                    schedule: parts[..5].join(" "),
                    command: parts[6..].join(" "),
                    user: parts[5].to_string(),
                    source: "/etc/crontab".to_string(),
                });
            }
        }
    }

    let cron_d = format!("{}/etc/cron.d", root_path);
    if std::path::Path::new(&cron_d).exists() {
        let mut dir = tokio::fs::read_dir(&cron_d).await?;
        while let Ok(Some(entry)) = dir.next_entry().await {
            let path = entry.path();
            if path.is_file() {
                let content = tokio::fs::read_to_string(&path).await?;
                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() || trimmed.starts_with('#') {
                        continue;
                    }
                    let parts: Vec<&str> = trimmed.split_whitespace().collect();
                    if parts.len() >= 7 {
                        jobs.push(CronJob {
                            schedule: parts[..5].join(" "),
                            command: parts[6..].join(" "),
                            user: parts[5].to_string(),
                            source: path.to_string_lossy().to_string(),
                        });
                    }
                }
            }
        }
    }

    Ok(jobs)
}

pub async fn analyze_systemd_journal(machine_path: &str) -> Result<Vec<EvtxEvent>> {
    let output = Command::new("journalctl")
        .arg("--output=json")
        .arg("--no-pager")
        .arg("--directory")
        .arg(format!("{}/var/log/journal", machine_path))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    let mut events = Vec::new();

    if let Ok(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        for line in stdout.lines() {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                let event_id = json
                    .get("__REALTIME_TIMESTAMP")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<u64>().ok())
                    .map(|ts| (ts / 1_000_000) as u32)
                    .unwrap_or(0);

                let timestamp = json
                    .get("__REALTIME_TIMESTAMP")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<u64>().ok())
                    .map(|ts| {
                        chrono::DateTime::from_timestamp((ts / 1_000_000) as i64, 0)
                            .map(|dt| dt.to_rfc3339())
                            .unwrap_or_default()
                    })
                    .unwrap_or_default();

                events.push(EvtxEvent {
                    event_id,
                    timestamp,
                    level: json
                        .get("PRIORITY")
                        .and_then(|v| v.as_str())
                        .unwrap_or("6")
                        .to_string(),
                    provider: json
                        .get("SYSLOG_IDENTIFIER")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    channel: "systemd".to_string(),
                    computer: json
                        .get("_HOSTNAME")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    event_data: json
                        .get("MESSAGE")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                });
            }
        }
    }

    Ok(events)
}

pub async fn analyze_macos_artifacts(root_path: &str) -> Result<Vec<RegistryValue>> {
    let mut entries = Vec::new();

    let unified_log = analyze_unified_log(root_path).await?;
    entries.extend(unified_log);

    Ok(entries)
}

async fn analyze_unified_log(_root_path: &str) -> Result<Vec<RegistryValue>> {
    let mut entries = Vec::new();

    let output = Command::new("log")
        .arg("show")
        .arg("--predicate")
        .arg("eventMessage contains \"USB\" OR eventMessage contains \"mount\"")
        .arg("--last")
        .arg("7d")
        .arg("--style")
        .arg("json")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await;

    if let Ok(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            if let Some(arr) = json.as_array() {
                for item in arr {
                    entries.push(RegistryValue {
                        key_path: "unified_log".to_string(),
                        value_name: item
                            .get("eventMessage")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        value_type: "log_entry".to_string(),
                        value_data: item
                            .get("timestamp")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        last_write: None,
                    });
                }
            }
        }
    }

    Ok(entries)
}
