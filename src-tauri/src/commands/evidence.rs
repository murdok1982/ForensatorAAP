use forensator_core::lifecycle::EvidenceState;
use forensator_core::rbac::Permission;
use serde::Serialize;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::{Evidence, NewEvidence};
use crate::error::ForensatorError;
use crate::security;

#[tauri::command]
pub async fn list_evidences(
    case_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<Evidence>, String> {
    security::authorize_case_permission(&pool, &token, &case_id, Permission::ReadCase).await?;

    let evidences = sqlx::query_as::<_, Evidence>(
        "SELECT * FROM evidences
         WHERE case_id = ?1 AND deleted_at IS NULL
         ORDER BY acquired_at DESC",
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
    let (_, evidence) =
        security::authorize_evidence_permission(&pool, &token, &evidence_id, Permission::ReadCase)
            .await?;
    Ok(evidence)
}

#[tauri::command]
pub async fn add_evidence(
    data: NewEvidence,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Evidence, String> {
    let context = security::authorize_case_permission(
        &pool,
        &token,
        &data.case_id,
        Permission::RegisterEvidence,
    )
    .await?;

    if ![
        "disk", "mobile", "memory", "network", "firmware", "file", "other",
    ]
    .contains(&data.source_type.as_str())
    {
        return Err(
            ForensatorError::Validation("Tipo de evidencia no valido".to_string()).to_string(),
        );
    }

    let source_path = data.source_path.as_ref().ok_or_else(|| {
        ForensatorError::Validation("La ruta de origen es obligatoria".to_string()).to_string()
    })?;

    let resolved = security::authorize_read_path(&context, source_path)?;
    let metadata = tokio::fs::metadata(&resolved).await.map_err(|e| {
        ForensatorError::Validation(format!("Ruta de evidencia invalida: {e}")).to_string()
    })?;
    let is_block_device = {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileTypeExt;
            metadata.file_type().is_block_device()
        }
        #[cfg(not(unix))]
        {
            false
        }
    };

    if !metadata.is_file() && !is_block_device {
        return Err(ForensatorError::Validation(
            "La evidencia debe ser un archivo regular o un dispositivo de bloque".to_string(),
        )
        .to_string());
    }

    // Hashing a live block device at registration would read the entire device
    // and would not be a stable snapshot. The acquisition engine computes the
    // stream digest during the image operation and records it in the manifest.
    let digests = if metadata.is_file() {
        Some(forensator_core::hash::hash_file(&resolved).map_err(|e| {
            ForensatorError::Forensic(format!("No se pudo calcular el hash: {e}")).to_string()
        })?)
    } else {
        None
    };

    let existing_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM evidences WHERE case_id = ?1 AND deleted_at IS NULL",
    )
    .bind(&data.case_id)
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let item_number = data
        .item_number
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_string())
        .unwrap_or_else(|| format!("ITEM-{:04}", existing_count + 1));

    let id = Uuid::new_v4().to_string();
    let operation_id = chain::new_operation_id();
    let now = chrono::Utc::now().to_rfc3339();

    let evidence = Evidence {
        id: id.clone(),
        case_id: data.case_id.clone(),
        item_number,
        description: data.description.clone(),
        source_type: data.source_type.clone(),
        source_path: Some(source_path.clone()),
        acquisition_method: data.acquisition_method.clone(),
        sha256_hash: digests.as_ref().map(|value| value.sha256.clone()),
        md5_hash: digests.as_ref().map(|value| value.md5.clone()),
        size_bytes: digests
            .as_ref()
            .map(|value| value.size_bytes as i64)
            .or_else(|| {
                crate::acquisition::platform::source_size(&resolved).map(|value| value as i64)
            }),
        acquired_at: now.clone(),
        acquired_by: context.user.id.clone(),
        sha512_hash: digests.as_ref().map(|value| value.sha512.clone()),
        status: EvidenceState::Registered.as_str().to_string(),
        verification_status: "UNVERIFIED".to_string(),
        storage_path: Some(source_path.clone()),
        is_working_copy: false,
        parent_evidence_id: None,
        deleted_at: None,
        legal_hold: false,
        updated_at: Some(now.clone()),
        operation_id: Some(operation_id.clone()),
    };

    sqlx::query(
        "INSERT INTO evidences
         (id, case_id, item_number, description, source_type, source_path, acquisition_method,
          sha256_hash, md5_hash, size_bytes, acquired_at, acquired_by, sha512_hash, status,
          verification_status, storage_path, is_working_copy, parent_evidence_id, updated_at,
          operation_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, 0,
                 NULL, ?17, ?18)",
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
    .bind(evidence.size_bytes)
    .bind(&evidence.acquired_at)
    .bind(&evidence.acquired_by)
    .bind(&evidence.sha512_hash)
    .bind(&evidence.status)
    .bind(&evidence.verification_status)
    .bind(&evidence.storage_path)
    .bind(&evidence.updated_at)
    .bind(&evidence.operation_id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence.id,
        None,
        &context.user.id,
        "REGISTERED",
        Some("evidence registered with initial digests"),
        &operation_id,
        Some(serde_json::json!({
            "sha256": digests.as_ref().map(|value| value.sha256.clone()),
            "sha512": digests.as_ref().map(|value| value.sha512.clone()),
            "md5_for_compatibility": digests.as_ref().map(|value| value.md5.clone()),
            "size_bytes": digests.as_ref().map(|value| value.size_bytes)
                .or_else(|| crate::acquisition::platform::source_size(&resolved)),
            "source_path": source_path,
            "block_device": is_block_device,
            "limitation": if is_block_device {
                Some("el dispositivo no se hashea al registrar; la adquisicion calcula el hash del flujo")
            } else {
                None
            },
        })),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(evidence)
}

/// Soft delete only: evidence metadata and custody history are preserved.
#[tauri::command]
pub async fn delete_evidence(
    evidence_id: String,
    reason: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<(), String> {
    if reason.trim().is_empty() {
        return Err(ForensatorError::Validation(
            "Debe indicar el motivo de la baja logica".to_string(),
        )
        .to_string());
    }

    let (context, evidence) = security::authorize_evidence_permission(
        &pool,
        &token,
        &evidence_id,
        Permission::ModifyCase,
    )
    .await?;

    if evidence.legal_hold {
        return Err(ForensatorError::Validation(
            "La evidencia tiene retencion legal activa; no se puede eliminar".to_string(),
        )
        .to_string());
    }

    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query(
        "UPDATE evidences SET deleted_at = ?1, updated_at = ?1
         WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(&evidence_id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "SOFT_DELETED",
        Some(&reason),
        &chain::new_operation_id(),
        None,
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn get_analysis(
    analysis_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<crate::db::models::Analysis, String> {
    let analysis =
        sqlx::query_as::<_, crate::db::models::Analysis>("SELECT * FROM analyses WHERE id = ?1")
            .bind(&analysis_id)
            .fetch_optional(&*pool)
            .await
            .map_err(|e| ForensatorError::Database(e).to_string())?
            .ok_or_else(|| {
                ForensatorError::NotFound("Analisis no encontrado".to_string()).to_string()
            })?;

    security::authorize_evidence_permission(
        &pool,
        &token,
        &analysis.evidence_id,
        Permission::ReadCase,
    )
    .await?;

    Ok(analysis)
}

#[derive(Serialize)]
pub struct EvidenceVerification {
    pub evidence_id: String,
    pub status: String,
    pub expected_sha256: Option<String>,
    pub actual_sha256: Option<String>,
    pub checked_at: String,
    pub error: Option<String>,
}

/// Recomputes the digest from the stored bytes and compares it with the value
/// recorded at registration/acquisition. A missing file or a missing recorded
/// hash is an explicit failure, never a silent success.
#[tauri::command]
pub async fn verify_evidence_integrity(
    evidence_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<EvidenceVerification, String> {
    let (context, evidence) = security::authorize_evidence_permission(
        &pool,
        &token,
        &evidence_id,
        Permission::VerifyCustody,
    )
    .await?;

    let checked_at = chrono::Utc::now().to_rfc3339();
    let path = evidence
        .storage_path
        .clone()
        .or_else(|| evidence.source_path.clone());

    let Some(path) = path else {
        return Ok(EvidenceVerification {
            evidence_id,
            status: "UNVERIFIED".to_string(),
            expected_sha256: evidence.sha256_hash,
            actual_sha256: None,
            checked_at,
            error: Some("la evidencia no tiene ruta almacenada".to_string()),
        });
    };

    let resolved = match security::authorize_read_path(&context, &path) {
        Ok(path) => path,
        Err(error) => {
            return Ok(EvidenceVerification {
                evidence_id,
                status: "UNVERIFIED".to_string(),
                expected_sha256: evidence.sha256_hash,
                actual_sha256: None,
                checked_at,
                error: Some(error),
            })
        }
    };

    let digest = match forensator_core::hash::hash_file(&resolved) {
        Ok(digest) => digest,
        Err(error) => {
            return Ok(EvidenceVerification {
                evidence_id,
                status: "UNVERIFIED".to_string(),
                expected_sha256: evidence.sha256_hash,
                actual_sha256: None,
                checked_at,
                error: Some(error.to_string()),
            })
        }
    };

    let (status, error) = match forensator_core::hash::require_match(
        evidence.sha256_hash.as_deref(),
        &digest.sha256,
        "evidencia",
    ) {
        Ok(()) => ("VERIFIED".to_string(), None),
        Err(error) => ("FAILED".to_string(), Some(error.to_string())),
    };

    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "INTEGRITY_VERIFIED",
        Some(&format!("integrity check result: {status}")),
        &chain::new_operation_id(),
        Some(serde_json::json!({
            "expected_sha256": evidence.sha256_hash,
            "actual_sha256": digest.sha256,
            "status": status,
        })),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(EvidenceVerification {
        evidence_id,
        status,
        expected_sha256: evidence.sha256_hash,
        actual_sha256: Some(digest.sha256),
        checked_at,
        error,
    })
}

/// Moves an evidence item through the explicit lifecycle. Sealing requires a
/// successful independent integrity check.
#[tauri::command]
pub async fn transition_evidence_state(
    evidence_id: String,
    new_state: String,
    reason: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Evidence, String> {
    if reason.trim().is_empty() {
        return Err(ForensatorError::Validation(
            "Debe indicar el motivo de la transicion".to_string(),
        )
        .to_string());
    }

    let (context, evidence) = security::authorize_evidence_permission(
        &pool,
        &token,
        &evidence_id,
        Permission::ModifyCase,
    )
    .await?;

    let from = EvidenceState::parse(&evidence.status).map_err(|e| e.to_string())?;
    let to = EvidenceState::parse(&new_state).map_err(|e| e.to_string())?;
    from.require_transition(to).map_err(|e| e.to_string())?;

    if to == EvidenceState::Sealed {
        let path = evidence
            .storage_path
            .as_deref()
            .or(evidence.source_path.as_deref())
            .ok_or_else(|| {
                ForensatorError::Validation(
                    "No se puede sellar evidencia sin ruta almacenada".to_string(),
                )
                .to_string()
            })?;
        let resolved = security::authorize_read_path(&context, path)?;
        let digest = forensator_core::hash::hash_file(&resolved).map_err(|e| e.to_string())?;
        forensator_core::hash::require_match(
            evidence.sha256_hash.as_deref(),
            &digest.sha256,
            "sellado",
        )
        .map_err(|e| e.to_string())?;
    }

    let operation_id = chain::new_operation_id();
    let now = chrono::Utc::now().to_rfc3339();
    let verification = if to == EvidenceState::Sealed {
        "VERIFIED"
    } else {
        &evidence.verification_status
    };

    sqlx::query(
        "UPDATE evidences SET status = ?1, verification_status = ?2, updated_at = ?3
         WHERE id = ?4",
    )
    .bind(to.as_str())
    .bind(verification)
    .bind(&now)
    .bind(&evidence_id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_evidence_event(
        &pool,
        &evidence.case_id,
        &evidence_id,
        None,
        &context.user.id,
        "STATE_TRANSITION",
        Some(&reason),
        &operation_id,
        Some(serde_json::json!({
            "from": from.as_str(),
            "to": to.as_str(),
        })),
    )
    .await
    .map_err(|e| e.to_string())?;

    let updated = sqlx::query_as::<_, Evidence>("SELECT * FROM evidences WHERE id = ?1")
        .bind(&evidence_id)
        .fetch_one(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(updated)
}
