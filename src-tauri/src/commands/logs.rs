use forensator_core::rbac::Permission;
use sqlx::SqlitePool;

use crate::analysis;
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
    let (context, evidence) = security::authorize_evidence_permission(
        &pool,
        &token,
        &evidence_id,
        Permission::AnalyzeEvidence,
    )
    .await?;

    let allowed_os = ["windows", "linux", "macos"];
    if !allowed_os.contains(&os_type.as_str()) {
        return Err(ForensatorError::Validation(format!(
            "Sistema operativo no soportado: {os_type}"
        ))
        .to_string());
    }

    let resolved = security::authorize_read_path(&context, &source_path)?;

    let job = analysis::start(&pool, &evidence_id, "logs").await?;
    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "ANALYSIS_STARTED",
        Some(&format!(
            "{os_type} artifact analysis on {}",
            resolved.display()
        )),
        &job.operation_id,
        None,
    )
    .await
    .map_err(|e| e.to_string())?;

    let resolved_str = resolved.display().to_string();
    let result = match os_type.as_str() {
        "windows" => artifacts::analyze_windows_artifacts(&resolved_str).await,
        "linux" => artifacts::analyze_linux_artifacts(&resolved_str).await,
        "macos" => artifacts::analyze_macos_artifacts(&resolved_str).await,
        _ => unreachable!(),
    };

    let result = match result {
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
    let total_artifacts: usize = result
        .categories
        .iter()
        .map(|category| category.artifacts.len())
        .sum();
    let message = format!(
        "Analisis de artefactos {os_type} completado. {} categorias, {} artefactos, {} eventos de linea temporal.",
        result.categories.len(),
        total_artifacts,
        result.timeline.len(),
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
        module: "logs".to_string(),
        status: "completed".to_string(),
        message,
    })
}
