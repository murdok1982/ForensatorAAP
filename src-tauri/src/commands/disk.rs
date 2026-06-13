use sqlx::SqlitePool;
use tauri::Emitter;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::AnalysisResult;
use crate::error::ForensatorError;
use crate::events::{ForensicProgress, ForensicComplete, ForensicError};
use crate::forensic::disk::{self, ImagingFormat};
use crate::security;

#[tauri::command]
pub async fn start_disk_imaging(
    evidence_id: String,
    dest_path: String,
    imaging_format: Option<String>,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
    app_handle: tauri::AppHandle,
) -> std::result::Result<AnalysisResult, String> {
    let session = security::validate_session(&*pool, &token).await?;
    security::validate_evidence_path(&dest_path)?;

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

    if disk::is_system_drive(&source_path) {
        return Err(ForensatorError::Validation(
            "No se permite imaging de discos del sistema operativo del examinador".to_string()
        ).to_string());
    }

    let format_enum = match imaging_format.as_deref() {
        Some("e01") => ImagingFormat::E01,
        Some("aff4") => ImagingFormat::Aff4,
        _ => ImagingFormat::Raw,
    };

    let analysis_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO analyses (id, evidence_id, module, status, started_at) VALUES (?1, ?2, ?3, ?4, ?5)"
    )
    .bind(&analysis_id)
    .bind(&evidence_id)
    .bind("disk")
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
        Some(&format!("Disk imaging started: {} -> {}", source_path, dest_path)),
    )
    .await
    .map_err(|e| e.to_string())?;

    let progress_cb = {
        let app = app_handle.clone();
        let op_id = analysis_id.clone();
        move |p: disk::ImagingProgress| {
            let _ = app.emit(
                "forensic-progress",
                ForensicProgress::new(&op_id, "disk_imaging")
                    .with_progress(p.percent, &format!("Procesando: {:.1}%", p.percent))
                    .with_bytes(p.bytes_processed, p.total_bytes),
            );
        }
    };

    let result = match disk::acquire_disk_image(&source_path, &dest_path, format_enum, Some(&progress_cb)).await {
        Ok(r) => r,
        Err(e) => {
            let _ = app_handle.emit(
                "forensic-error",
                ForensicError::new(&analysis_id, "disk_imaging", &e.to_string()),
            );
            return Err(e.to_string());
        }
    };

    let completed_at = chrono::Utc::now().to_rfc3339();
    let findings = serde_json::json!({
        "image_path": result.image_path,
        "sha256": result.sha256,
        "md5": result.md5,
        "size_bytes": result.size_bytes,
        "format": result.format,
        "verified": result.verified,
        "duration_seconds": result.duration_seconds,
    });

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

    sqlx::query(
        "UPDATE evidences SET sha256_hash = ?1, md5_hash = ?2, size_bytes = ?3, acquisition_method = ?4 WHERE id = ?5"
    )
    .bind(&result.sha256)
    .bind(&result.md5)
    .bind(result.size_bytes as i64)
    .bind(&result.format)
    .bind(&evidence_id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_custody_action(
        &*pool,
        &evidence_id,
        "analyzed",
        &session.user_id,
        None,
        Some(&format!("Disk imaging completed. SHA-256: {}", result.sha256)),
    )
    .await
    .map_err(|e| e.to_string())?;

    let _ = app_handle.emit(
        "forensic-complete",
        ForensicComplete::new(&analysis_id, "disk_imaging", "Disk imaging completed successfully")
            .with_findings(findings),
    );

    Ok(AnalysisResult {
        analysis_id,
        evidence_id,
        module: "disk".to_string(),
        status: "completed".to_string(),
        message: format!(
            "Disk imaging completed successfully. Format: {}, Size: {} bytes, Verified: {}",
            result.format, result.size_bytes, result.verified
        ),
    })
}
