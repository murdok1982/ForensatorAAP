use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::{Evidence, NewEvidence};
use crate::error::ForensatorError;
use crate::forensic::hash;
use crate::security;
use std::path::Path;

#[tauri::command]
pub async fn list_evidences(
    case_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<Evidence>, String> {
    security::validate_session(&*pool, &token).await?;

    let evidences = sqlx::query_as::<_, Evidence>(
        "SELECT * FROM evidences WHERE case_id = ?1 ORDER BY acquired_at DESC"
    )
    .bind(&case_id)
    .fetch_all(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(evidences)
}

#[tauri::command]
pub async fn get_evidence(
    evidence_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Evidence, String> {
    security::validate_session(&*pool, &token).await?;

    let evidence: Option<Evidence> = sqlx::query_as::<_, Evidence>(
        "SELECT * FROM evidences WHERE id = ?1"
    )
    .bind(&evidence_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    evidence.ok_or_else(|| ForensatorError::NotFound("Evidence not found".to_string()).to_string())
}

#[tauri::command]
pub async fn add_evidence(
    data: NewEvidence,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Evidence, String> {
    let session = security::validate_session(&*pool, &token).await?;

    if let Some(ref path) = data.source_path {
        security::validate_evidence_path(path)?;
    }

    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    let (sha256, md5, size) = if let Some(ref path) = data.source_path {
        let p = Path::new(path);
        if p.exists() {
            let (s, m) = hash::compute_file_hashes(p).await
                .map_err(|e| e.to_string())?;
            let meta = tokio::fs::metadata(p).await.map_err(|e| e.to_string())?;
            (Some(s), Some(m), Some(meta.len() as i64))
        } else {
            (None, None, None)
        }
    } else {
        (None, None, None)
    };

    let evidence = Evidence {
        id: id.clone(),
        case_id: data.case_id.clone(),
        item_number: data.item_number.clone(),
        description: data.description.clone(),
        source_type: data.source_type.clone(),
        source_path: data.source_path.clone(),
        acquisition_method: data.acquisition_method.clone(),
        sha256_hash: sha256,
        md5_hash: md5,
        size_bytes: size,
        acquired_at: now.clone(),
        acquired_by: session.user_id.clone(),
    };

    sqlx::query(
        "INSERT INTO evidences (id, case_id, item_number, description, source_type, source_path, acquisition_method, sha256_hash, md5_hash, size_bytes, acquired_at, acquired_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)"
    )
    .bind(&evidence.id)
    .bind(&evidence.case_id)
    .bind(&evidence.item_number)
    .bind(&evidence.description)
    .bind(&evidence.source_type)
    .bind(&evidence.source_path)
    .bind(&evidence.acquisition_method)
    .bind(&evidence.sha256_hash)
    .bind(&evidence.md5_hash)
    .bind(&evidence.size_bytes)
    .bind(&evidence.acquired_at)
    .bind(&evidence.acquired_by)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_custody_action(
        &*pool,
        &id,
        "acquired",
        &session.user_id,
        None,
        Some("Evidence registered in the system"),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(evidence)
}

#[tauri::command]
pub async fn delete_evidence(
    evidence_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<(), String> {
    let session = security::validate_session(&*pool, &token).await?;

    let evidence: Option<Evidence> = sqlx::query_as::<_, Evidence>(
        "SELECT * FROM evidences WHERE id = ?1"
    )
    .bind(&evidence_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let evidence = evidence.ok_or_else(|| ForensatorError::NotFound("Evidence not found".to_string()).to_string())?;

    if evidence.acquired_by != session.user_id {
        return Err(ForensatorError::Auth("No tiene permisos para eliminar esta evidencia".to_string()).to_string());
    }

    chain::record_custody_action(
        &*pool,
        &evidence_id,
        "evidence_deleted",
        &session.user_id,
        None,
        Some(&format!("Evidence deleted: {}", evidence.item_number)),
    )
    .await
    .map_err(|e| e.to_string())?;

    sqlx::query("DELETE FROM evidences WHERE id = ?1")
        .bind(&evidence_id)
        .execute(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(())
}
