use forensator_core::rbac::Permission;
use sqlx::SqlitePool;

use crate::analysis;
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
    let (context, evidence) = security::authorize_evidence_permission(
        &pool,
        &token,
        &evidence_id,
        Permission::AnalyzeEvidence,
    )
    .await?;

    let resolved = security::authorize_read_path(&context, &pcap_path)?;

    let job = analysis::start(&pool, &evidence_id, "network").await?;
    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "ANALYSIS_STARTED",
        Some(&format!("network analysis on {}", resolved.display())),
        &job.operation_id,
        None,
    )
    .await
    .map_err(|e| e.to_string())?;

    let result = match network::analyze_pcap(&resolved.display().to_string()).await {
        Ok(result) => result,
        Err(error) => {
            let message = error.to_string();
            let _ = analysis::fail(&pool, &job.analysis_id, &message).await;
            let _ = chain::record_evidence_event(
                &pool,
                &evidence.case_id,
                &evidence_id,
                None,
                &context.user.id,
                "ANALYSIS_FAILED",
                Some(&message),
                &job.operation_id,
                None,
            )
            .await;
            return Err(message);
        }
    };

    let findings =
        serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?;

    let message = format!(
        "Analisis de red completado. {} conexiones, {} consultas DNS, {} transacciones HTTP; los contadores no equivalen por si solos a hallazgos confirmados.",
        result.connections.len(),
        result.dns_queries.len(),
        result.http_transactions.len(),
    );

    analysis::complete(&pool, &job.analysis_id, &findings, &message).await?;
    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "ANALYSIS_COMPLETED",
        Some(&message),
        &job.operation_id,
        Some(findings),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(AnalysisResult {
        analysis_id: job.analysis_id,
        evidence_id,
        module: "network".to_string(),
        status: "completed".to_string(),
        message,
    })
}
