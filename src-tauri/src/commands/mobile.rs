use forensator_core::rbac::Permission;
use sqlx::SqlitePool;

use crate::analysis;
use crate::custody::chain;
use crate::db::models::AnalysisResult;
use crate::error::ForensatorError;
use crate::forensic::mobile;
use crate::security;

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn start_mobile_extraction(
    evidence_id: String,
    device_type: String,
    device_id: Option<String>,
    output_dir: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<AnalysisResult, String> {
    let (context, evidence) = security::authorize_evidence_permission(
        &pool,
        &token,
        &evidence_id,
        Permission::AcquireEvidence,
    )
    .await?;

    let resolved_output = security::authorize_write_directory(&context, &output_dir)?;
    tokio::fs::create_dir_all(&resolved_output)
        .await
        .map_err(|e| {
            ForensatorError::Validation(format!("No se pudo crear el directorio: {e}")).to_string()
        })?;

    let job = analysis::start(&pool, &evidence_id, "mobile").await?;
    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "ACQUISITION_STARTED",
        Some(&format!("extraccion movil {device_type}")),
        &job.operation_id,
        None,
    )
    .await
    .map_err(|e| e.to_string())?;

    let result = match device_type.as_str() {
        "android" => {
            let device = device_id.ok_or_else(|| {
                ForensatorError::Validation(
                    "Se requiere el identificador del dispositivo Android".to_string(),
                )
                .to_string()
            })?;
            let categories = vec!["sms", "contacts", "calls", "photos", "apps"];
            mobile::extract_android_data(
                &device,
                &resolved_output.display().to_string(),
                &categories,
            )
            .await
        }
        "ios" => {
            let udid = device_id.ok_or_else(|| {
                ForensatorError::Validation("Se requiere el UDID del dispositivo iOS".to_string())
                    .to_string()
            })?;
            mobile::extract_ios_data(&udid, &resolved_output.display().to_string()).await
        }
        other => {
            return Err(ForensatorError::Validation(format!(
                "Tipo de dispositivo no soportado: {other}"
            ))
            .to_string())
        }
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
                "ACQUISITION_FAILED",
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
        "Extraccion movil completada. {} elementos mediante {}. Este metodo es una extraccion logica; no equivale a una adquisicion fisica completa.",
        result.items_extracted, result.extraction_type
    );

    analysis::complete(&pool, &job.analysis_id, &findings, &message).await?;
    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "ACQUISITION_COMPLETED",
        Some(&message),
        &job.operation_id,
        Some(findings),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(AnalysisResult {
        analysis_id: job.analysis_id,
        evidence_id,
        module: "mobile".to_string(),
        status: "completed".to_string(),
        message,
    })
}

#[tauri::command]
pub async fn detect_mobile_devices(
    device_type: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<mobile::MobileDevice>, String> {
    security::authorize_global_permission(&pool, &token, Permission::AnalyzeEvidence).await?;

    match device_type.as_str() {
        "android" => mobile::detect_android_devices()
            .await
            .map_err(|e| e.to_string()),
        "ios" => mobile::detect_ios_devices()
            .await
            .map_err(|e| e.to_string()),
        other => Err(format!("Tipo de dispositivo no soportado: {other}")),
    }
}
