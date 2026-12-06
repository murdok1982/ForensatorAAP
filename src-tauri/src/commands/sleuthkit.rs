use forensator_core::rbac::Permission;
use sqlx::SqlitePool;

use crate::analysis;
use crate::custody::chain;
use crate::db::models::AnalysisResult;
use crate::error::ForensatorError;
use crate::forensic::sleuthkit;
use crate::security;

#[tauri::command]
pub async fn analyze_image_filesystem(
    evidence_id: String,
    image_path: String,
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

    let resolved = security::authorize_read_path(&context, &image_path)?;
    let image = resolved.display().to_string();

    let job = analysis::start(&pool, &evidence_id, "sleuthkit").await?;
    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "ANALYSIS_STARTED",
        Some(&format!("filesystem analysis on {image}")),
        &job.operation_id,
        None,
    )
    .await
    .map_err(|e| e.to_string())?;

    let work = async {
        let partitions = sleuthkit::detect_filesystem(&image).await?;
        let mut total_files = 0usize;
        let mut deleted_files = 0usize;
        let mut timeline_events = 0usize;

        for partition in &partitions {
            let offset = partition.start_sector * 512;
            total_files += sleuthkit::list_files(&image, offset, true).await?.len();
            deleted_files += sleuthkit::list_deleted_files(&image, offset).await?.len();
            timeline_events += sleuthkit::generate_timeline(&image, offset).await?.len();
        }

        Ok::<serde_json::Value, ForensatorError>(serde_json::json!({
            "partitions": partitions,
            "total_files": total_files,
            "deleted_files": deleted_files,
            "timeline_events": timeline_events,
            "note": "counts are parser output; they are not confirmed findings",
        }))
    }
    .await;

    let findings = match work {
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
        "Analisis de filesystem completado. {} particiones, {} entradas, {} eliminadas, {} eventos de timeline.",
        findings["partitions"].as_array().map(|items| items.len()).unwrap_or(0),
        findings["total_files"].as_u64().unwrap_or(0),
        findings["deleted_files"].as_u64().unwrap_or(0),
        findings["timeline_events"].as_u64().unwrap_or(0),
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
        module: "sleuthkit".to_string(),
        status: "completed".to_string(),
        message,
    })
}

#[tauri::command]
pub async fn list_image_files(
    image_path: String,
    offset: u64,
    recursive: Option<bool>,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<sleuthkit::FileEntry>, String> {
    let context =
        security::authorize_global_permission(&pool, &token, Permission::AnalyzeEvidence).await?;
    let resolved = security::authorize_read_path(&context, &image_path)?;

    sleuthkit::list_files(
        &resolved.display().to_string(),
        offset,
        recursive.unwrap_or(true),
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn extract_file_from_image(
    image_path: String,
    offset: u64,
    inode: u64,
    dest_path: String,
    evidence_id: Option<String>,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<String, String> {
    let context =
        security::authorize_global_permission(&pool, &token, Permission::AnalyzeEvidence).await?;
    let resolved_image = security::authorize_read_path(&context, &image_path)?;
    let resolved_dest = security::authorize_write_path(&context, &dest_path, false)?;

    let sha256 = sleuthkit::extract_file(
        &resolved_image.display().to_string(),
        offset,
        inode,
        &resolved_dest.display().to_string(),
    )
    .await
    .map_err(|e| e.to_string())?;

    if let Some(evidence_id) = evidence_id {
        let (_, evidence) = security::authorize_evidence_permission(
            &pool,
            &token,
            &evidence_id,
            Permission::AnalyzeEvidence,
        )
        .await?;

        chain::record_evidence_event(
            &pool,
            &evidence.case_id,
            &evidence_id,
            None,
            &context.user.id,
            "FILE_EXTRACTED",
            Some(&format!(
                "inodo {inode} extraido de {} a {} (SHA-256: {sha256})",
                resolved_image.display(),
                resolved_dest.display()
            )),
            &chain::new_operation_id(),
            Some(serde_json::json!({
                "inode": inode,
                "source_image": resolved_image.display().to_string(),
                "destination": resolved_dest.display().to_string(),
                "sha256": sha256,
            })),
        )
        .await
        .map_err(|e| e.to_string())?;
    }

    Ok(sha256)
}

#[tauri::command]
pub async fn generate_image_timeline(
    image_path: String,
    offset: u64,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<sleuthkit::TimelineEvent>, String> {
    let context =
        security::authorize_global_permission(&pool, &token, Permission::AnalyzeEvidence).await?;
    let resolved = security::authorize_read_path(&context, &image_path)?;

    sleuthkit::generate_timeline(&resolved.display().to_string(), offset)
        .await
        .map_err(|e| e.to_string())
}
