use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::AnalysisResult;
use crate::error::ForensatorError;
use crate::forensic::artifacts;
use crate::security;

#[tauri::command]
pub async fn start_log_analysis(
    evidence_id: String,
    os_type: String,
    source_path: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<AnalysisResult, String> {
    let session = security::validate_session(&*pool, &token).await?;

    security::validate_evidence_path(&source_path)?;

    let allowed_os = ["windows", "linux", "macos"];
    if !allowed_os.contains(&os_type.as_str()) {
        return Err(ForensatorError::Validation(format!("Unsupported OS type: {}", os_type)).to_string());
    }
    let analysis_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO analyses (id, evidence_id, module, status, started_at) VALUES (?1, ?2, ?3, ?4, ?5)"
    )
    .bind(&analysis_id)
    .bind(&evidence_id)
    .bind("logs")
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
        Some(&format!("Log analysis started for {} system", os_type)),
    )
    .await
    .map_err(|e| e.to_string())?;

    let result = match os_type.as_str() {
        "windows" => artifacts::analyze_windows_artifacts(&source_path).await.map_err(|e| e.to_string())?,
        "linux" => artifacts::analyze_linux_artifacts(&source_path).await.map_err(|e| e.to_string())?,
        "macos" => artifacts::analyze_macos_artifacts(&source_path).await.map_err(|e| e.to_string())?,
        _ => return Err(ForensatorError::Validation(format!("Unsupported OS type: {}", os_type)).to_string()),
    };

    let completed_at = chrono::Utc::now().to_rfc3339();
    let findings = serde_json::to_value(&result)
        .map_err(|e| ForensatorError::Serialization(e).to_string())?;

    let total_artifacts: usize = result.categories.iter().map(|c| c.artifacts.len()).sum();
    let msg = format!(
        "Log analysis completed for {} system. {} categories, {} artifacts analyzed, {} timeline events.",
        os_type,
        result.categories.len(),
        total_artifacts,
        result.timeline.len(),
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
        module: "logs".to_string(),
        status: "completed".to_string(),
        message: msg,
    })
}
