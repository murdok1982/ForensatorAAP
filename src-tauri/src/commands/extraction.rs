use forensator_core::rbac::Permission;
use sqlx::SqlitePool;

use crate::analysis;
use crate::custody::chain;
use crate::db::models::AnalysisResult;
use crate::error::ForensatorError;
use crate::forensic::{anti_forensics, browser, encryption, file_carving};
use crate::security;

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn start_extraction_techniques(
    evidence_id: String,
    technique: String,
    source_path: String,
    output_dir: Option<String>,
    offset: Option<u64>,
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

    let resolved_source = security::authorize_read_path(&context, &source_path)?;
    let source_str = resolved_source.display().to_string();

    let job = analysis::start(&pool, &evidence_id, &technique).await?;
    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "ANALYSIS_STARTED",
        Some(&format!("tecnica {technique} sobre {source_str}")),
        &job.operation_id,
        None,
    )
    .await
    .map_err(|e| e.to_string())?;

    let output_directory = match output_dir {
        Some(path) => {
            let resolved = security::authorize_write_directory(&context, &path)?;
            tokio::fs::create_dir_all(&resolved).await.map_err(|e| {
                ForensatorError::Validation(format!("No se pudo crear el directorio: {e}"))
                    .to_string()
            })?;
            Some(resolved.display().to_string())
        }
        None => None,
    };

    let execution = async {
        match technique.as_str() {
            "file_carving" => {
                let out = output_directory.as_ref().ok_or_else(|| {
                    ForensatorError::Validation(
                        "output_dir es obligatorio para file_carving".to_string(),
                    )
                })?;
                let result = file_carving::carve_with_photorec(&source_str, out).await?;
                Ok::<serde_json::Value, ForensatorError>(
                    serde_json::to_value(&result).map_err(ForensatorError::Serialization)?,
                )
            }
            "signature_carving" => {
                let out = output_directory.as_ref().ok_or_else(|| {
                    ForensatorError::Validation(
                        "output_dir es obligatorio para signature_carving".to_string(),
                    )
                })?;
                let signatures = file_carving::default_signatures();
                let result =
                    file_carving::carve_by_signatures(&source_str, out, &signatures).await?;
                Ok(serde_json::to_value(&result).map_err(ForensatorError::Serialization)?)
            }
            "browser_chrome" => {
                let result = browser::analyze_chrome(&source_str).await?;
                Ok(serde_json::to_value(&result).map_err(ForensatorError::Serialization)?)
            }
            "browser_firefox" => {
                let result = browser::analyze_firefox(&source_str).await?;
                Ok(serde_json::to_value(&result).map_err(ForensatorError::Serialization)?)
            }
            "encryption_detection" => {
                let result = encryption::detect_encryption(&source_str).await?;
                Ok(serde_json::to_value(&result).map_err(ForensatorError::Serialization)?)
            }
            "veracrypt_detection" => {
                let result = encryption::detect_veracrypt(&source_str).await?;
                Ok(serde_json::to_value(&result).map_err(ForensatorError::Serialization)?)
            }
            "timestomping_detection" => {
                let result =
                    anti_forensics::detect_timestomping(&source_str, offset.unwrap_or(0)).await?;
                Ok(serde_json::to_value(&result).map_err(ForensatorError::Serialization)?)
            }
            "ads_detection" => {
                let result =
                    anti_forensics::detect_alternate_data_streams(&source_str, offset.unwrap_or(0))
                        .await?;
                Ok(serde_json::to_value(&result).map_err(ForensatorError::Serialization)?)
            }
            "file_slack_analysis" => {
                let result =
                    anti_forensics::analyze_file_slack(&source_str, offset.unwrap_or(0)).await?;
                Ok(serde_json::to_value(&result).map_err(ForensatorError::Serialization)?)
            }
            "unallocated_analysis" => {
                let result =
                    anti_forensics::analyze_unallocated_space(&source_str, offset.unwrap_or(0))
                        .await?;
                Ok(serde_json::to_value(&result).map_err(ForensatorError::Serialization)?)
            }
            "steganography_detection" => {
                let result = anti_forensics::detect_steganography(&source_str).await?;
                Ok(serde_json::to_value(&result).map_err(ForensatorError::Serialization)?)
            }
            "data_wiping_detection" => {
                let result =
                    anti_forensics::detect_data_wiping(&source_str, offset.unwrap_or(0)).await?;
                Ok(serde_json::to_value(&result).map_err(ForensatorError::Serialization)?)
            }
            other => Err(ForensatorError::Validation(format!(
                "Tecnica no soportada: {other}"
            ))),
        }
    }
    .await;

    let findings = match execution {
        Ok(findings) => findings,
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

    let message = format!(
        "Tecnica '{technique}' completada. Los resultados requieren validacion del examinador."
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
        module: technique,
        status: "completed".to_string(),
        message,
    })
}
