//! Analysis job lifecycle helpers.
//!
//! Every analysis must end in `completed` or `failed`. A job left in
//! `running` forever is treated as a defect: these helpers are the only place
//! that writes analysis status.

use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::error::ForensatorError;

pub struct StartedAnalysis {
    pub analysis_id: String,
    pub operation_id: String,
}

pub async fn start(
    pool: &SqlitePool,
    evidence_id: &str,
    module: &str,
) -> std::result::Result<StartedAnalysis, String> {
    let analysis_id = Uuid::new_v4().to_string();
    let operation_id = chain::new_operation_id();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO analyses (id, evidence_id, module, status, started_at, operation_id)
         VALUES (?1, ?2, ?3, 'running', ?4, ?5)",
    )
    .bind(&analysis_id)
    .bind(evidence_id)
    .bind(module)
    .bind(&now)
    .bind(&operation_id)
    .execute(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(StartedAnalysis {
        analysis_id,
        operation_id,
    })
}

pub async fn complete(
    pool: &SqlitePool,
    analysis_id: &str,
    findings: &serde_json::Value,
    message: &str,
) -> std::result::Result<(), String> {
    sqlx::query(
        "UPDATE analyses SET status = 'completed', completed_at = ?1, findings_json = ?2,
         report_excerpt = ?3, error_message = NULL WHERE id = ?4",
    )
    .bind(chrono::Utc::now().to_rfc3339())
    .bind(findings.to_string())
    .bind(message)
    .bind(analysis_id)
    .execute(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;
    Ok(())
}

pub async fn fail(
    pool: &SqlitePool,
    analysis_id: &str,
    error: &str,
) -> std::result::Result<(), String> {
    sqlx::query(
        "UPDATE analyses SET status = 'failed', completed_at = ?1, error_message = ?2
         WHERE id = ?3",
    )
    .bind(chrono::Utc::now().to_rfc3339())
    .bind(error)
    .bind(analysis_id)
    .execute(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;
    Ok(())
}
