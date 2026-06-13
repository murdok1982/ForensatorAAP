use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::AnalysisResult;
use crate::error::ForensatorError;
use crate::forensic::network;
use crate::security;

#[tauri::command]
pub async fn start_network_analysis(
    evidence_id: String,
    pcap_path: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<AnalysisResult, String> {
    let session = security::validate_session(&*pool, &token).await?;

    security::validate_evidence_path(&pcap_path)?;

    let analysis_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO analyses (id, evidence_id, module, status, started_at) VALUES (?1, ?2, ?3, ?4, ?5)"
    )
    .bind(&analysis_id)
    .bind(&evidence_id)
    .bind("network")
    .bind("running")
    .bind(&now)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_custody_action(
        &*pool,
        &evidence_id,
        "analyzed",
        &session.user_id,
        None,
        Some(&format!("Network analysis started on PCAP: {}", pcap_path)),
    )
    .await
    .map_err(|e| e.to_string())?;

    let result = network::analyze_pcap(&pcap_path)
        .await
        .map_err(|e| e.to_string())?;

    let completed_at = chrono::Utc::now().to_rfc3339();
    let findings = serde_json::to_value(&result)
        .map_err(|e| ForensatorError::Serialization(e).to_string())?;

    let msg = format!(
        "Network analysis completed. {} connections, {} DNS queries, {} HTTP transactions, {} anomalies detected.",
        result.connections.len(),
        result.dns_queries.len(),
        result.http_transactions.len(),
        result.anomalies.len(),
    );

    sqlx::query(
        "UPDATE analyses SET status = ?1, completed_at = ?2, findings_json = ?3, report_excerpt = ?4 WHERE id = ?5"
    )
    .bind("completed")
    .bind(&completed_at)
    .bind(&findings.to_string())
    .bind(&msg)
    .bind(&analysis_id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_custody_action(
        &*pool,
        &evidence_id,
        "analyzed",
        &session.user_id,
        None,
        Some(&msg),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(AnalysisResult {
        analysis_id,
        evidence_id,
        module: "network".to_string(),
        status: "completed".to_string(),
        message: msg,
    })
}
