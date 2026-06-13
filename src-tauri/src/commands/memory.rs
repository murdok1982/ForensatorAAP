use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::AnalysisResult;
use crate::error::ForensatorError;
use crate::forensic::memory;
use crate::security;

#[tauri::command]
pub async fn start_memory_analysis(
    evidence_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<AnalysisResult, String> {
    let session = security::validate_session(&*pool, &token).await?;

    let evidence = sqlx::query_as::<_, crate::db::models::Evidence>(
        "SELECT * FROM evidences WHERE id = ?1"
    )
    .bind(&evidence_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?
    .ok_or_else(|| ForensatorError::NotFound("Evidence not found".to_string()).to_string())?;

    let source_path = evidence.source_path
        .ok_or_else(|| ForensatorError::Validation("Evidence has no source path".to_string()).to_string())?;

    security::validate_evidence_path(&source_path)?;

    let analysis_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO analyses (id, evidence_id, module, status, started_at) VALUES (?1, ?2, ?3, ?4, ?5)"
    )
    .bind(&analysis_id)
    .bind(&evidence_id)
    .bind("memory")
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
        Some("Memory forensics analysis started"),
    )
    .await
    .map_err(|e| e.to_string())?;

    let plugins = vec![
        "windows.pslist.PsList",
        "windows.netscan.NetScan",
        "windows.dlllist.DllList",
        "windows.ssdt.SSDT",
        "windows.hooks.Hooks",
        "windows.filescan.FileScan",
    ];

    let result = memory::analyze_memory(&source_path, &plugins)
        .await
        .map_err(|e| e.to_string())?;

    let completed_at = chrono::Utc::now().to_rfc3339();
    let findings = serde_json::to_value(&result)
        .map_err(|e| ForensatorError::Serialization(e).to_string())?;

    let total_findings: usize = result.analyses.iter().map(|a| a.findings_count).sum();

    sqlx::query(
        "UPDATE analyses SET status = ?1, completed_at = ?2, findings_json = ?3 WHERE id = ?4"
    )
    .bind("completed")
    .bind(&completed_at)
    .bind(&findings.to_string())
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
        Some(&format!("Memory analysis completed. {} plugins executed, {} total findings.", plugins.len(), total_findings)),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(AnalysisResult {
        analysis_id,
        evidence_id,
        module: "memory".to_string(),
        status: "completed".to_string(),
        message: format!(
            "Memory analysis completed. {} plugins executed, {} total findings.",
            plugins.len(),
            total_findings
        ),
    })
}
