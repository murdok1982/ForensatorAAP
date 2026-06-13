use sqlx::SqlitePool;
use uuid::Uuid;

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
    let session = security::validate_session(&*pool, &token).await?;
    security::validate_evidence_path(&image_path)?;

    let analysis_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO analyses (id, evidence_id, module, status, started_at) VALUES (?1, ?2, ?3, ?4, ?5)"
    )
    .bind(&analysis_id)
    .bind(&evidence_id)
    .bind("sleuthkit")
    .bind("running")
    .bind(&now)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_custody_action(
        &*pool, &evidence_id, "analyzed", &session.user_id, None,
        Some(&format!("Filesystem analysis started: {}", image_path)),
    )
    .await
    .map_err(|e| e.to_string())?;

    let partitions = sleuthkit::detect_filesystem(&image_path).await.map_err(|e| e.to_string())?;
    let mut all_files = Vec::new();
    let mut all_deleted = Vec::new();
    let mut all_timeline = Vec::new();

    for partition in &partitions {
        let offset = partition.start_sector * 512;
        let files = sleuthkit::list_files(&image_path, offset, true).await.map_err(|e| e.to_string())?;
        all_files.extend(files);
        let deleted = sleuthkit::list_deleted_files(&image_path, offset).await.map_err(|e| e.to_string())?;
        all_deleted.extend(deleted);
        let timeline = sleuthkit::generate_timeline(&image_path, offset).await.map_err(|e| e.to_string())?;
        all_timeline.extend(timeline);
    }

    let completed_at = chrono::Utc::now().to_rfc3339();
    let findings = serde_json::json!({
        "partitions": partitions,
        "total_files": all_files.len(),
        "deleted_files": all_deleted.len(),
        "timeline_events": all_timeline.len(),
    });

    let msg = format!(
        "Análisis de filesystem completado. {} particiones, {} archivos, {} eliminados, {} eventos de timeline.",
        partitions.len(), all_files.len(), all_deleted.len(), all_timeline.len()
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
        &*pool, &evidence_id, "analyzed", &session.user_id, None, Some(&msg),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(AnalysisResult {
        analysis_id,
        evidence_id,
        module: "sleuthkit".to_string(),
        status: "completed".to_string(),
        message: msg,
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
    security::validate_session(&*pool, &token).await?;
    security::validate_evidence_path(&image_path)?;

    let rec = recursive.unwrap_or(true);
    sleuthkit::list_files(&image_path, offset, rec)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn extract_file_from_image(
    image_path: String,
    offset: u64,
    inode: u64,
    dest_path: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<String, String> {
    let session = security::validate_session(&*pool, &token).await?;
    security::validate_evidence_path(&image_path)?;
    security::validate_evidence_path(&dest_path)?;

    let sha256 = sleuthkit::extract_file(&image_path, offset, inode, &dest_path)
        .await
        .map_err(|e| e.to_string())?;

    chain::record_custody_action(
        &*pool, "N/A", "file_extracted", &session.user_id, None,
        Some(&format!("Extracted inode {} from {} -> {} (SHA-256: {})", inode, image_path, dest_path, sha256)),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(sha256)
}

#[tauri::command]
pub async fn generate_image_timeline(
    image_path: String,
    offset: u64,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<sleuthkit::TimelineEvent>, String> {
    security::validate_session(&*pool, &token).await?;
    security::validate_evidence_path(&image_path)?;

    sleuthkit::generate_timeline(&image_path, offset)
        .await
        .map_err(|e| e.to_string())
}
