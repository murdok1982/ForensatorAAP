use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PcapMetadata {
    pub file_path: String,
    pub file_size: u64,
    pub packet_count: usize,
    pub capture_start: Option<String>,
    pub capture_end: Option<String>,
    pub total_bytes: u64,
    pub duration_seconds: Option<f64>,
    pub top_protocol: Option<String>,
    pub tcp_conversations: usize,
    pub udp_conversations: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConnection {
    pub src_ip: String,
    pub dst_ip: String,
    pub src_port: u16,
    pub dst_port: u16,
    pub protocol: String,
    pub timestamp: Option<String>,
    pub bytes_transferred: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsQuery {
    pub timestamp: String,
    pub query: String,
    pub query_type: String,
    pub response: Option<String>,
    pub src_ip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpTransaction {
    pub timestamp: String,
    pub method: String,
    pub uri: String,
    pub host: String,
    pub status_code: Option<u16>,
    pub src_ip: String,
    pub dst_ip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkAnalysisResult {
    pub metadata: PcapMetadata,
    pub connections: Vec<NetworkConnection>,
    pub dns_queries: Vec<DnsQuery>,
    pub http_transactions: Vec<HttpTransaction>,
    pub anomalies: Vec<String>,
}

pub async fn analyze_pcap(pcap_path: &str) -> Result<NetworkAnalysisResult> {
    let path = Path::new(pcap_path);
    let metadata = tokio::fs::metadata(path).await?;
    let file_size = metadata.len();

    let tshark_meta = run_tshark_metadata(pcap_path).await?;
    let connections = extract_connections(pcap_path).await?;
    let dns_queries = extract_dns_queries(pcap_path).await?;
    let http_transactions = extract_http_transactions(pcap_path).await?;
    let anomalies = detect_anomalies(&connections, &dns_queries, &http_transactions);

    Ok(NetworkAnalysisResult {
        metadata: PcapMetadata {
            file_path: pcap_path.to_string(),
            file_size,
            packet_count: tshark_meta.packet_count,
            capture_start: tshark_meta.capture_start,
            capture_end: tshark_meta.capture_end,
            total_bytes: tshark_meta.total_bytes,
            duration_seconds: tshark_meta.duration_seconds,
            top_protocol: tshark_meta.top_protocol,
            tcp_conversations: tshark_meta.tcp_conversations,
            udp_conversations: tshark_meta.udp_conversations,
        },
        connections,
        dns_queries,
        http_transactions,
        anomalies,
    })
}

struct TsharkStats {
    packet_count: usize,
    capture_start: Option<String>,
    capture_end: Option<String>,
    total_bytes: u64,
    duration_seconds: Option<f64>,
    top_protocol: Option<String>,
    tcp_conversations: usize,
    udp_conversations: usize,
}

async fn run_tshark_metadata(pcap_path: &str) -> Result<TsharkStats> {
    let output = tokio::process::Command::new("tshark")
        .arg("-r")
        .arg(pcap_path)
        .arg("-q")
        .arg("-z")
        .arg("io,stat,0")
        .arg("-z")
        .arg("conv,tcp")
        .arg("-z")
        .arg("conv,udp")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("tshark failed: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_tshark_stats(&stdout)
}

fn parse_tshark_stats(output: &str) -> Result<TsharkStats> {
    let mut packet_count = 0usize;
    let mut total_bytes = 0u64;
    let mut duration_seconds = None;
    let mut top_protocol = None;
    let mut tcp_conversations = 0usize;
    let mut udp_conversations = 0usize;
    let mut capture_start = None;
    let mut capture_end = None;

    let mut section = "";
    for line in output.lines() {
        let trimmed = line.trim();

        if trimmed.contains("IO Statistics") {
            section = "io";
            continue;
        }
        if trimmed.contains("TCP Conversations") {
            section = "tcp";
            continue;
        }
        if trimmed.contains("UDP Conversations") {
            section = "udp";
            continue;
        }

        match section {
            "io" => {
                if trimmed.starts_with('|') && trimmed.contains("<>") {
                    if let Some(stats) = parse_io_stat_line(trimmed) {
                        packet_count = stats.0;
                        total_bytes = stats.1;
                        if let Some(dur) = stats.2 {
                            duration_seconds = Some(dur);
                        }
                    }
                }
                if let Some((start, end)) = parse_time_range(trimmed) {
                    capture_start = Some(start);
                    capture_end = Some(end);
                }
            }
            "tcp" => {
                if trimmed.contains('|')
                    && !trimmed.starts_with("TCP Conversations")
                    && !trimmed.starts_with("Filter:")
                    && !trimmed.is_empty()
                    && !trimmed.starts_with('<')
                    && !trimmed.starts_with("===")
                {
                    let parts: Vec<&str> = trimmed.split('|').collect();
                    if parts.len() >= 2 {
                        let addr_part = parts[0].trim();
                        if addr_part.contains(':') || addr_part.contains('.') {
                            tcp_conversations += 1;
                        }
                    }
                }
            }
            "udp"
                if trimmed.contains('|')
                    && !trimmed.starts_with("UDP Conversations")
                    && !trimmed.starts_with("Filter:")
                    && !trimmed.is_empty()
                    && !trimmed.starts_with('<')
                    && !trimmed.starts_with("===") =>
            {
                let parts: Vec<&str> = trimmed.split('|').collect();
                if parts.len() >= 2 {
                    let addr_part = parts[0].trim();
                    if addr_part.contains(':') || addr_part.contains('.') {
                        udp_conversations += 1;
                    }
                }
            }
            _ => {}
        }
    }

    if tcp_conversations >= udp_conversations && tcp_conversations > 0 {
        top_protocol = Some("TCP".to_string());
    } else if udp_conversations > 0 {
        top_protocol = Some("UDP".to_string());
    }

    Ok(TsharkStats {
        packet_count,
        capture_start,
        capture_end,
        total_bytes,
        duration_seconds,
        top_protocol,
        tcp_conversations,
        udp_conversations,
    })
}

fn parse_io_stat_line(line: &str) -> Option<(usize, u64, Option<f64>)> {
    let parts: Vec<&str> = line.split('|').collect();
    if parts.len() < 3 {
        return None;
    }

    let time_range_part = parts.get(1)?.trim();
    let stats_part = parts.get(2)?.trim();

    let duration = if time_range_part.contains("<>") {
        let range = time_range_part
            .trim_start_matches('<')
            .trim_end_matches('>');
        let range = range.trim();
        parse_duration_from_range(range)
    } else {
        None
    };

    let stat_fields: Vec<&str> = stats_part.split_whitespace().collect();
    if stat_fields.len() >= 2 {
        let packets: usize = stat_fields[0].parse().ok()?;
        let bytes: u64 = stat_fields[1].parse().ok()?;
        return Some((packets, bytes, duration));
    }

    None
}

fn parse_duration_from_range(range: &str) -> Option<f64> {
    if let Some(secs_str) = range.strip_suffix('s') {
        return secs_str.parse::<f64>().ok();
    }
    range.parse::<f64>().ok()
}

fn parse_time_range(line: &str) -> Option<(String, String)> {
    if !line.contains("<>") {
        return None;
    }
    let start_idx = line.find('<')?;
    let end_idx = line.find('>')?;
    if start_idx >= end_idx {
        return None;
    }
    let range = &line[start_idx + 1..end_idx];
    let range = range.trim();

    let parts: Vec<&str> = range.splitn(2, '-').collect();
    if parts.len() == 2 {
        let start = parts[0].trim().to_string();
        let end = parts[1].trim().to_string();
        if !start.is_empty() && !end.is_empty() {
            return Some((start, end));
        }
    }
    None
}

async fn extract_connections(pcap_path: &str) -> Result<Vec<NetworkConnection>> {
    let output = tokio::process::Command::new("tshark")
        .arg("-r")
        .arg(pcap_path)
        .arg("-T")
        .arg("fields")
        .arg("-e")
        .arg("ip.src")
        .arg("-e")
        .arg("ip.dst")
        .arg("-e")
        .arg("tcp.srcport")
        .arg("-e")
        .arg("tcp.dstport")
        .arg("-e")
        .arg("ip.proto")
        .arg("-E")
        .arg("separator=|")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("tshark connections failed: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut connections = Vec::new();

    for line in stdout.lines() {
        let fields: Vec<&str> = line.split('|').collect();
        if fields.len() >= 5 {
            connections.push(NetworkConnection {
                src_ip: fields[0].to_string(),
                dst_ip: fields[1].to_string(),
                src_port: fields[2].parse().unwrap_or(0),
                dst_port: fields[3].parse().unwrap_or(0),
                protocol: fields[4].to_string(),
                timestamp: None,
                bytes_transferred: 0,
            });
        }
    }

    Ok(connections)
}

async fn extract_dns_queries(pcap_path: &str) -> Result<Vec<DnsQuery>> {
    let output = tokio::process::Command::new("tshark")
        .arg("-r")
        .arg(pcap_path)
        .arg("-Y")
        .arg("dns")
        .arg("-T")
        .arg("fields")
        .arg("-e")
        .arg("frame.time")
        .arg("-e")
        .arg("dns.qry.name")
        .arg("-e")
        .arg("dns.qry.type")
        .arg("-e")
        .arg("dns.a")
        .arg("-e")
        .arg("ip.src")
        .arg("-E")
        .arg("separator=|")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("tshark dns failed: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut queries = Vec::new();

    for line in stdout.lines() {
        let fields: Vec<&str> = line.split('|').collect();
        if fields.len() >= 5 {
            queries.push(DnsQuery {
                timestamp: fields[0].to_string(),
                query: fields[1].to_string(),
                query_type: fields[2].to_string(),
                response: if fields[3].is_empty() {
                    None
                } else {
                    Some(fields[3].to_string())
                },
                src_ip: fields[4].to_string(),
            });
        }
    }

    Ok(queries)
}

async fn extract_http_transactions(pcap_path: &str) -> Result<Vec<HttpTransaction>> {
    let output = tokio::process::Command::new("tshark")
        .arg("-r")
        .arg(pcap_path)
        .arg("-Y")
        .arg("http")
        .arg("-T")
        .arg("fields")
        .arg("-e")
        .arg("frame.time")
        .arg("-e")
        .arg("http.request.method")
        .arg("-e")
        .arg("http.request.uri")
        .arg("-e")
        .arg("http.host")
        .arg("-e")
        .arg("http.response.code")
        .arg("-e")
        .arg("ip.src")
        .arg("-e")
        .arg("ip.dst")
        .arg("-E")
        .arg("separator=|")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("tshark http failed: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut transactions = Vec::new();

    for line in stdout.lines() {
        let fields: Vec<&str> = line.split('|').collect();
        if fields.len() >= 7 {
            transactions.push(HttpTransaction {
                timestamp: fields[0].to_string(),
                method: fields[1].to_string(),
                uri: fields[2].to_string(),
                host: fields[3].to_string(),
                status_code: fields[4].parse().ok(),
                src_ip: fields[5].to_string(),
                dst_ip: fields[6].to_string(),
            });
        }
    }

    Ok(transactions)
}

fn detect_anomalies(
    connections: &[NetworkConnection],
    dns_queries: &[DnsQuery],
    http_transactions: &[HttpTransaction],
) -> Vec<String> {
    let mut anomalies = Vec::new();

    let suspicious_ports = [4444, 5555, 6666, 1337, 31337, 8888];
    for conn in connections {
        if suspicious_ports.contains(&conn.dst_port) {
            anomalies.push(format!(
                "Suspicious port detected: {}:{} -> {}:{}",
                conn.src_ip, conn.src_port, conn.dst_ip, conn.dst_port
            ));
        }
    }

    for query in dns_queries {
        if query.query.contains("tor2web") || query.query.contains(".onion") {
            anomalies.push(format!("Tor-related DNS query: {}", query.query));
        }
    }

    for txn in http_transactions {
        if let Some(status) = txn.status_code {
            if status >= 400 {
                anomalies.push(format!(
                    "HTTP error {} on {} {}",
                    status, txn.method, txn.uri
                ));
            }
        }
    }

    anomalies
}
