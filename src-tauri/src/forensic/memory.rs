use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryAnalysisResult {
    pub plugin: String,
    pub output: String,
    pub findings_count: usize,
    pub parsed_data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolatilityReport {
    pub image_path: String,
    pub profile: Option<String>,
    pub analyses: Vec<MemoryAnalysisResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub ppid: u32,
    pub name: String,
    pub create_time: Option<String>,
    pub exit_time: Option<String>,
    pub threads: u32,
    pub handles: u32,
    pub session_id: u32,
    pub wow64: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConnection {
    pub proto: String,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: String,
    pub remote_port: u16,
    pub state: String,
    pub pid: u32,
    pub process_name: String,
    pub create_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DllInfo {
    pub pid: u32,
    pub process_name: String,
    pub base_address: String,
    pub size: u64,
    pub name: String,
    pub path: String,
    pub load_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuspiciousFinding {
    pub plugin: String,
    pub severity: String,
    pub description: String,
    pub pid: Option<u32>,
    pub process_name: Option<String>,
    pub details: String,
}

pub async fn analyze_memory(memory_image: &str, plugins: &[&str]) -> Result<VolatilityReport> {
    let mut analyses = Vec::new();

    for plugin in plugins {
        let result = run_volatility_plugin(memory_image, plugin).await?;
        analyses.push(result);
    }

    Ok(VolatilityReport {
        image_path: memory_image.to_string(),
        profile: None,
        analyses,
    })
}

async fn run_volatility_plugin(image: &str, plugin: &str) -> Result<MemoryAnalysisResult> {
    let output = Command::new("vol")
        .arg("-f")
        .arg(image)
        .arg(plugin)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| {
            ForensatorError::ExternalTool(format!("Volatility 3 failed for {}: {}", plugin, e))
        })?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let lines: Vec<&str> = stdout.lines().collect();
    let findings_count = if lines.len() > 2 { lines.len() - 2 } else { 0 };

    let parsed_data = parse_plugin_output(plugin, &stdout);

    Ok(MemoryAnalysisResult {
        plugin: plugin.to_string(),
        output: stdout,
        findings_count,
        parsed_data,
    })
}

fn parse_plugin_output(plugin: &str, output: &str) -> Option<serde_json::Value> {
    if plugin.contains("pslist") || plugin.contains("PsList") {
        Some(serde_json::to_value(parse_pslist(output)).ok()?)
    } else if plugin.contains("netscan") || plugin.contains("NetScan") {
        Some(serde_json::to_value(parse_netscan(output)).ok()?)
    } else if plugin.contains("dlllist") || plugin.contains("DllList") {
        Some(serde_json::to_value(parse_dlllist(output)).ok()?)
    } else if plugin.contains("malfind") || plugin.contains("Malfind") {
        Some(serde_json::to_value(parse_malfind(output)).ok()?)
    } else {
        None
    }
}

fn parse_pslist(output: &str) -> Vec<ProcessInfo> {
    let mut processes = Vec::new();

    for line in output.lines().skip(2) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 6 {
            continue;
        }

        let pid: u32 = parts[0].parse().unwrap_or(0);
        let ppid: u32 = parts[1].parse().unwrap_or(0);
        let name = parts.get(2).unwrap_or(&"").to_string();
        let threads: u32 = parts.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
        let handles: u32 = parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);

        if pid == 0 && name.is_empty() {
            continue;
        }

        processes.push(ProcessInfo {
            pid,
            ppid,
            name,
            create_time: None,
            exit_time: None,
            threads,
            handles,
            session_id: 0,
            wow64: false,
        });
    }

    processes
}

fn parse_netscan(output: &str) -> Vec<NetworkConnection> {
    let mut connections = Vec::new();

    for line in output.lines().skip(2) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 6 {
            continue;
        }

        let offset = parts[0];
        let proto = parts.get(1).unwrap_or(&"").to_string();
        let local_parts: Vec<&str> = parts.get(2).unwrap_or(&"").split(':').collect();
        let local_addr = local_parts.first().unwrap_or(&"").to_string();
        let local_port: u16 = local_parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);

        let remote_parts: Vec<&str> = parts.get(3).unwrap_or(&"").split(':').collect();
        let remote_addr = remote_parts.first().unwrap_or(&"").to_string();
        let remote_port: u16 = remote_parts
            .get(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);

        let state = parts.get(4).unwrap_or(&"").to_string();
        let pid: u32 = parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(0);
        let process_name = parts.get(6).unwrap_or(&"").to_string();

        if offset.is_empty() {
            continue;
        }

        connections.push(NetworkConnection {
            proto,
            local_addr,
            local_port,
            remote_addr,
            remote_port,
            state,
            pid,
            process_name,
            create_time: None,
        });
    }

    connections
}

fn parse_dlllist(output: &str) -> Vec<DllInfo> {
    let mut dlls = Vec::new();
    let mut current_pid: u32 = 0;
    let mut current_name = String::new();

    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed.contains("Pid") && trimmed.contains("Process") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if let Some(pid_str) = parts.iter().find(|p| p.chars().all(|c| c.is_ascii_digit())) {
                current_pid = pid_str.parse().unwrap_or(0);
            }
            if let Some(name) = parts
                .iter()
                .find(|p| p.contains(".exe") || p.contains(".dll"))
            {
                current_name = name.to_string();
            }
            continue;
        }

        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 3 {
            let base = parts[0].to_string();
            let size: u64 = parts[1].parse().unwrap_or(0);
            let path = parts.last().unwrap_or(&"").to_string();
            let name = std::path::Path::new(&path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            dlls.push(DllInfo {
                pid: current_pid,
                process_name: current_name.clone(),
                base_address: base,
                size,
                name,
                path,
                load_time: None,
            });
        }
    }

    dlls
}

fn parse_malfind(output: &str) -> Vec<SuspiciousFinding> {
    let mut findings = Vec::new();
    let mut current_section = String::new();

    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed.contains("Pid:") {
            current_section = trimmed.to_string();
            continue;
        }

        if trimmed.contains("MZ") || trimmed.contains("PE") {
            let pid = extract_pid_from_line(&current_section);
            findings.push(SuspiciousFinding {
                plugin: "malfind".to_string(),
                severity: "high".to_string(),
                description: "PE header found in memory region (possible code injection)"
                    .to_string(),
                pid: Some(pid),
                process_name: None,
                details: format!("{} | {}", current_section, trimmed),
            });
        }

        if trimmed.contains("suspicious") || trimmed.contains("anomalous") {
            let pid = extract_pid_from_line(&current_section);
            findings.push(SuspiciousFinding {
                plugin: "malfind".to_string(),
                severity: "medium".to_string(),
                description: trimmed.to_string(),
                pid: Some(pid),
                process_name: None,
                details: current_section.clone(),
            });
        }
    }

    findings
}

fn extract_pid_from_line(line: &str) -> u32 {
    let re = regex::Regex::new(r"Pid:\s*(\d+)").ok();
    re.and_then(|r| r.captures(line))
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok())
        .unwrap_or(0)
}

pub async fn detect_processes(memory_image: &str) -> Result<MemoryAnalysisResult> {
    run_volatility_plugin(memory_image, "windows.pslist.PsList").await
}

pub async fn detect_network_connections(memory_image: &str) -> Result<MemoryAnalysisResult> {
    run_volatility_plugin(memory_image, "windows.netscan.NetScan").await
}

pub async fn detect_loaded_dlls(memory_image: &str) -> Result<MemoryAnalysisResult> {
    run_volatility_plugin(memory_image, "windows.dlllist.DllList").await
}

pub async fn detect_rootkits(memory_image: &str) -> Result<MemoryAnalysisResult> {
    run_volatility_plugin(memory_image, "windows.ssdt.SSDT").await
}

pub async fn detect_hooks(memory_image: &str) -> Result<MemoryAnalysisResult> {
    run_volatility_plugin(memory_image, "windows.hooks.Hooks").await
}

pub async fn extract_files(memory_image: &str) -> Result<MemoryAnalysisResult> {
    run_volatility_plugin(memory_image, "windows.filescan.FileScan").await
}

pub async fn detect_malware(memory_image: &str) -> Result<MemoryAnalysisResult> {
    run_volatility_plugin(memory_image, "windows.malfind.Malfind").await
}

pub async fn detect_yara(memory_image: &str, rules_path: &str) -> Result<MemoryAnalysisResult> {
    let output = Command::new("vol")
        .arg("-f")
        .arg(memory_image)
        .arg("windows.yarascan.YaraScan")
        .arg("--yara-rules")
        .arg(rules_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("Volatility yarascan failed: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let lines: Vec<&str> = stdout.lines().collect();
    let findings_count = if lines.len() > 2 { lines.len() - 2 } else { 0 };

    Ok(MemoryAnalysisResult {
        plugin: "windows.yarascan.YaraScan".to_string(),
        output: stdout,
        findings_count,
        parsed_data: None,
    })
}

pub async fn acquire_memory_lime(output_path: &str) -> Result<String> {
    let output = Command::new("lime")
        .arg("--path")
        .arg(output_path)
        .arg("--digest")
        .arg("sha256")
        .arg("--format")
        .arg("lime")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("LiME failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "LiME error: {}",
            stderr
        )));
    }

    Ok(output_path.to_string())
}

pub async fn acquire_memory_winpmem(output_path: &str) -> Result<String> {
    let output = Command::new("winpmem.exe")
        .arg(output_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("WinPMem failed: {}", e)))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ForensatorError::ExternalTool(format!(
            "WinPMem error: {}",
            stderr
        )));
    }

    Ok(output_path.to_string())
}

pub async fn comprehensive_analysis(memory_image: &str) -> Result<VolatilityReport> {
    let plugins = vec![
        "windows.pslist.PsList",
        "windows.netscan.NetScan",
        "windows.dlllist.DllList",
        "windows.ssdt.SSDT",
        "windows.hooks.Hooks",
        "windows.filescan.FileScan",
        "windows.malfind.Malfind",
        "windows.registry.printkey.PrintKey",
        "windows.cmdline.CmdLine",
        "windows.envars.Envars",
    ];

    analyze_memory(memory_image, &plugins).await
}
