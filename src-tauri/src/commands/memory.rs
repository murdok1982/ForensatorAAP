use forensator_core::rbac::Permission;
use sqlx::SqlitePool;

use crate::analysis;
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
    let (context, evidence) = security::authorize_evidence_permission(
        &pool,
        &token,
        &evidence_id,
        Permission::AnalyzeEvidence,
    )
    .await?;

    if evidence.deleted_at.is_some() {
        return Err(
            ForensatorError::Validation("La evidencia esta dada de baja".to_string()).to_string(),
        );
    }

    let source_path = evidence.source_path.as_ref().ok_or_else(|| {
        ForensatorError::Validation("La evidencia no tiene ruta de origen".to_string()).to_string()
    })?;
    let resolved = security::authorize_read_path(&context, source_path)?;

    let job = analysis::start(&pool, &evidence_id, "memory").await?;
    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "ANALYSIS_STARTED",
        Some("memory analysis"),
        &job.operation_id,
        None,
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

    let result = match memory::analyze_memory(&resolved.display().to_string(), &plugins).await {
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
    let total_findings: usize = result.analyses.iter().map(|item| item.findings_count).sum();
    let message = format!(
        "Analisis de memoria completado. {} plugins ejecutados, {} resultados reportados por los plugins.",
        plugins.len(),
        total_findings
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
        Some(findings.clone()),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(AnalysisResult {
        analysis_id: job.analysis_id,
        evidence_id,
        module: "memory".to_string(),
        status: "completed".to_string(),
        message,
    })
}
