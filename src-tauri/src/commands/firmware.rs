use forensator_core::rbac::Permission;
use sqlx::SqlitePool;

use crate::analysis;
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
    let (context, evidence) = security::authorize_evidence_permission(
        &pool,
        &token,
        &evidence_id,
        Permission::AnalyzeEvidence,
    )
    .await?;

    let resolved_source = security::authorize_read_path(&context, &firmware_path)?;
    let resolved_output = security::authorize_write_directory(&context, &output_dir)?;
    tokio::fs::create_dir_all(&resolved_output)
        .await
        .map_err(|e| {
            ForensatorError::Validation(format!("No se pudo crear el directorio: {e}")).to_string()
        })?;

    let job = analysis::start(&pool, &evidence_id, "firmware").await?;
    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "ANALYSIS_STARTED",
        Some(&format!(
            "firmware analysis on {}",
            resolved_source.display()
        )),
        &job.operation_id,
        None,
    )
    .await
    .map_err(|e| e.to_string())?;

    let result = match firmware::analyze_firmware(
        &resolved_source.display().to_string(),
        &resolved_output.display().to_string(),
    )
    .await
    {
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
        "Analisis de firmware completado. {} sistemas de archivos, {} cadenas extraidas, {} credenciales potenciales, {} hallazgos. Los indicadores requieren validacion del examinador.",
        result.file_systems.len(),
        result.strings_found.len(),
        result.credentials.len(),
        result.findings.len(),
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
        module: "firmware".to_string(),
        status: "completed".to_string(),
        message,
    })
}
