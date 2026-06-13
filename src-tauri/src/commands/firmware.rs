use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::AnalysisResult;
use crate::error::ForensatorError;
use crate::forensic::firmware;
use crate::security;

#[tauri::command]
pub async fn start_firmware_analysis(
    evidence_id: String,
    firmware_path: String,
    output_dir: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<AnalysisResult, String> {
    let session = security::validate_session(&*pool, &token).await?;

    security::validate_evidence_path(&firmware_path)?;
    security::validate_evidence_path(&output_dir)?;
    let analysis_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO analyses (id, evidence_id, module, status, started_at) VALUES (?1, ?2, ?3, ?4, ?5)"
    )
    .bind(&analysis_id)
    .bind(&evidence_id)
    .bind("firmware")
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
        Some(&format!("Firmware analysis started: {}", firmware_path)),
    )
    .await
    .map_err(|e| e.to_string())?;

    let result = firmware::analyze_firmware(&firmware_path, &output_dir)
        .await
        .map_err(|e| e.to_string())?;

    let completed_at = chrono::Utc::now().to_rfc3339();
    let findings = serde_json::to_value(&result)
        .map_err(|e| ForensatorError::Serialization(e).to_string())?;

    let msg = format!(
        "Firmware analysis completed. {} file systems, {} strings extracted, {} credentials found, {} findings.",
        result.file_systems.len(),
        result.strings_found.len(),
        result.credentials.len(),
        result.findings.len(),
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
        module: "firmware".to_string(),
        status: "completed".to_string(),
        message: msg,
    })
}
