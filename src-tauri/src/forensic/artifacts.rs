use chrono::{Datelike, NaiveDate, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::error::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactCategory {
    pub name: String,
    pub os_type: String,
    pub artifacts: Vec<Artifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub name: String,
    pub path: String,
    pub description: String,
    pub data: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEvent {
    pub timestamp: String,
    pub source: String,
    pub event_type: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogAnalysisResult {
    pub os_type: String,
    pub categories: Vec<ArtifactCategory>,
    pub timeline: Vec<TimelineEvent>,
}

pub async fn analyze_windows_artifacts(system_root: &str) -> Result<LogAnalysisResult> {
    let mut categories = Vec::new();

    let event_logs = analyze_event_logs(system_root).await?;
    categories.push(event_logs);

    let registry = analyze_registry(system_root).await?;
    categories.push(registry);

    let prefetch = analyze_prefetch(system_root).await?;
    categories.push(prefetch);

    let shimcache = analyze_shimcache(system_root).await?;
    categories.push(shimcache);

    let amcache = analyze_amcache(system_root).await?;
    categories.push(amcache);

    let timeline = build_timeline(&categories).await;

    Ok(LogAnalysisResult {
        os_type: "windows".to_string(),
        categories,
        timeline,
    })
}

pub async fn analyze_linux_artifacts(root_path: &str) -> Result<LogAnalysisResult> {
    let mut categories = Vec::new();

    let var_logs = ArtifactCategory {
        name: "System Logs".to_string(),
        os_type: "linux".to_string(),
        artifacts: vec![
            scan_log_file(
                &format!("{}/var/log/syslog", root_path),
                "syslog",
                "System log",
            )
            .await?,
            scan_log_file(
                &format!("{}/var/log/auth.log", root_path),
                "auth.log",
                "Authentication log",
            )
            .await?,
            scan_log_file(
                &format!("{}/var/log/kern.log", root_path),
                "kern.log",
                "Kernel log",
            )
            .await?,
        ],
    };
    categories.push(var_logs);

    let bash_history = ArtifactCategory {
        name: "User Activity".to_string(),
        os_type: "linux".to_string(),
        artifacts: vec![
            scan_log_file(
                &format!("{}/root/.bash_history", root_path),
                "bash_history_root",
                "Root bash history",
            )
            .await?,
        ],
    };
    categories.push(bash_history);

    let timeline = build_timeline(&categories).await;

    Ok(LogAnalysisResult {
        os_type: "linux".to_string(),
        categories,
        timeline,
    })
}

pub async fn analyze_macos_artifacts(root_path: &str) -> Result<LogAnalysisResult> {
    let mut categories = Vec::new();

    let unified_logs = ArtifactCategory {
        name: "Unified Logs".to_string(),
        os_type: "macos".to_string(),
        artifacts: vec![
            scan_log_file(
                &format!("{}/var/log/system.log", root_path),
                "system_log",
                "macOS System Log",
            )
            .await?,
            scan_log_file(
                &format!("{}/var/log/install.log", root_path),
                "install_log",
                "macOS Installation Log",
            )
            .await?,
        ],
    };
    categories.push(unified_logs);

    let user_home = find_user_home(root_path).await;
    let user_activity = ArtifactCategory {
        name: "User Activity".to_string(),
        os_type: "macos".to_string(),
        artifacts: vec![
            scan_log_file(
                &format!("{}/.bash_history", user_home),
                "bash_history",
                "Bash command history",
            )
            .await?,
            scan_log_file(
                &format!("{}/.zsh_history", user_home),
                "zsh_history",
                "Zsh command history",
            )
            .await?,
            scan_log_file(
                &format!("{}/.sh_history", user_home),
                "sh_history",
                "Sh command history",
            )
            .await?,
        ],
    };
    categories.push(user_activity);

    let plist_files = ArtifactCategory {
        name: "Property Lists".to_string(),
        os_type: "macos".to_string(),
        artifacts: vec![
            scan_log_file(
                &format!(
                    "{}/Library/Preferences/com.apple.loginwindow.plist",
                    user_home
                ),
                "loginwindow",
                "Login window preferences and login history",
            )
            .await?,
            scan_log_file(
                &format!("{}/Library/Safari/History.plist", user_home),
                "safari_history",
                "Safari browser history",
            )
            .await?,
            scan_log_file(
                &format!(
                    "{}/Library/Preferences/com.apple.recentitems.plist",
                    user_home
                ),
                "recent_items",
                "Recently accessed applications and documents",
            )
            .await?,
            scan_log_file(
                &format!("{}/Library/Preferences/com.apple.finder.plist", user_home),
                "finder_prefs",
                "Finder preferences and recent locations",
            )
            .await?,
        ],
    };
    categories.push(plist_files);

    let timeline = build_timeline(&categories).await;

    Ok(LogAnalysisResult {
        os_type: "macos".to_string(),
        categories,
        timeline,
    })
}

async fn find_user_home(root_path: &str) -> String {
    let users_dir = format!("{}/Users", root_path);
    if let Ok(mut entries) = tokio::fs::read_dir(&users_dir).await {
        while let Ok(Some(entry)) = entries.next_entry().await {
            let name = entry.file_name().to_string_lossy().to_string();
            if name != "Shared" && name != ".localized" {
                return entry.path().to_string_lossy().to_string();
            }
        }
    }
    format!("{}/Users/user", root_path)
}

async fn analyze_event_logs(system_root: &str) -> Result<ArtifactCategory> {
    let evtx_path = format!("{}/Windows/System32/winevt/Logs", system_root);
    let mut artifacts = Vec::new();

    if Path::new(&evtx_path).exists() {
        let mut entries = tokio::fs::read_dir(&evtx_path).await?;
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "evtx") {
                artifacts.push(Artifact {
                    name: path
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    path: path.to_string_lossy().to_string(),
                    description: "Windows Event Log".to_string(),
                    data: None,
                });
            }
        }
    }

    Ok(ArtifactCategory {
        name: "Windows Event Logs".to_string(),
        os_type: "windows".to_string(),
        artifacts,
    })
}

async fn analyze_registry(system_root: &str) -> Result<ArtifactCategory> {
    let reg_path = format!("{}/Windows/System32/config", system_root);

    let artifacts = vec![
        Artifact {
            name: "SAM".to_string(),
            path: format!("{}/SAM", reg_path),
            description: "Security Account Manager".to_string(),
            data: None,
        },
        Artifact {
            name: "SYSTEM".to_string(),
            path: format!("{}/SYSTEM", reg_path),
            description: "System configuration".to_string(),
            data: None,
        },
        Artifact {
            name: "SOFTWARE".to_string(),
            path: format!("{}/SOFTWARE", reg_path),
            description: "Software configuration".to_string(),
            data: None,
        },
        Artifact {
            name: "NTUSER".to_string(),
            path: format!("{}/NTUSER.DAT", system_root),
            description: "User registry hive".to_string(),
            data: None,
        },
    ];

    Ok(ArtifactCategory {
        name: "Windows Registry".to_string(),
        os_type: "windows".to_string(),
        artifacts,
    })
}

async fn analyze_prefetch(system_root: &str) -> Result<ArtifactCategory> {
    let prefetch_path = format!("{}/Windows/Prefetch", system_root);
    let mut artifacts = Vec::new();

    if Path::new(&prefetch_path).exists() {
        let mut entries = tokio::fs::read_dir(&prefetch_path).await?;
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "pf") {
                artifacts.push(Artifact {
                    name: path
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    path: path.to_string_lossy().to_string(),
                    description: "Prefetch file".to_string(),
                    data: None,
                });
            }
        }
    }

    Ok(ArtifactCategory {
        name: "Prefetch Files".to_string(),
        os_type: "windows".to_string(),
        artifacts,
    })
}

async fn analyze_shimcache(system_root: &str) -> Result<ArtifactCategory> {
    Ok(ArtifactCategory {
        name: "ShimCache / AppCompatCache".to_string(),
        os_type: "windows".to_string(),
        artifacts: vec![Artifact {
            name: "AppCompatCache".to_string(),
            path: format!("{}/Windows/System32/config/SYSTEM", system_root),
            description: "Application Compatibility Cache (within SYSTEM hive)".to_string(),
            data: None,
        }],
    })
}

async fn analyze_amcache(system_root: &str) -> Result<ArtifactCategory> {
    Ok(ArtifactCategory {
        name: "AmCache".to_string(),
        os_type: "windows".to_string(),
        artifacts: vec![Artifact {
            name: "AmCache".to_string(),
            path: format!("{}/Windows/AppCompat/Programs/AmCache.hve", system_root),
            description: "Application compatibility cache".to_string(),
            data: None,
        }],
    })
}

async fn scan_log_file(path: &str, name: &str, description: &str) -> Result<Artifact> {
    let data = if Path::new(path).exists() {
        tokio::fs::read_to_string(path).await.ok()
    } else {
        None
    };

    Ok(Artifact {
        name: name.to_string(),
        path: path.to_string(),
        description: description.to_string(),
        data,
    })
}

async fn build_timeline(categories: &[ArtifactCategory]) -> Vec<TimelineEvent> {
    let mut timeline = Vec::new();

    for category in categories {
        for artifact in &category.artifacts {
            if let Some(ref data) = artifact.data {
                for line in data.lines() {
                    let line = line.trim();
                    if line.is_empty() {
                        continue;
                    }
                    if let Some(ts) = extract_timestamp(line) {
                        timeline.push(TimelineEvent {
                            timestamp: ts,
                            source: artifact.name.clone(),
                            event_type: category.name.clone(),
                            description: line.to_string(),
                        });
                    }
                }
            }

            if timeline.iter().all(|e| e.source != artifact.name) {
                let fallback_ts = get_file_modification_time(&artifact.path).await;
                timeline.push(TimelineEvent {
                    timestamp: fallback_ts,
                    source: artifact.name.clone(),
                    event_type: category.name.clone(),
                    description: artifact.description.clone(),
                });
            }
        }
    }

    timeline.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    timeline
}

async fn get_file_modification_time(path: &str) -> String {
    match tokio::fs::metadata(path).await {
        Ok(metadata) => {
            if let Ok(modified) = metadata.modified() {
                let datetime: chrono::DateTime<Utc> = modified.into();
                datetime.to_rfc3339()
            } else {
                Utc::now().to_rfc3339()
            }
        }
        Err(_) => Utc::now().to_rfc3339(),
    }
}

fn extract_timestamp(line: &str) -> Option<String> {
    if line.len() >= 20 && line.as_bytes().get(10) == Some(&b'T') {
        if let Ok(dt) =
            chrono::DateTime::parse_from_rfc3339(line.split_whitespace().next().unwrap_or(line))
        {
            return Some(dt.to_rfc3339());
        }
    }

    if line.len() >= 19
        && line.as_bytes().get(10) == Some(&b' ')
        && line.as_bytes().get(4) == Some(&b'-')
        && line.as_bytes().get(7) == Some(&b'-')
    {
        let ts_str = &line[..19];
        if let Ok(dt) = NaiveDateTime::parse_from_str(ts_str, "%Y-%m-%d %H:%M:%S") {
            let utc_dt = dt.and_utc();
            return Some(utc_dt.format("%Y-%m-%dT%H:%M:%SZ").to_string());
        }
    }

    if line.len() >= 15 {
        let potential = &line[..15];
        if potential.as_bytes().get(3) == Some(&b' ') {
            let normalized = normalize_spaces(potential);
            if let Ok(dt) = NaiveDateTime::parse_from_str(&normalized, "%b %d %H:%M:%S") {
                let year = Utc::now().year();
                let date = NaiveDate::from_ymd_opt(year, dt.month(), dt.day())?;
                let final_dt = NaiveDateTime::new(date, dt.time());
                return Some(final_dt.format("%Y-%m-%dT%H:%M:%SZ").to_string());
            }
        }
    }

    None
}

fn normalize_spaces(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut prev_space = false;
    for c in s.chars() {
        if c == ' ' {
            if !prev_space {
                result.push(' ');
            }
            prev_space = true;
        } else {
            result.push(c);
            prev_space = false;
        }
    }
    result
}
