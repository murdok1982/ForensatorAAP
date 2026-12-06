use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use forensator_core::lifecycle::EvidenceState;
use forensator_core::rbac::Permission;
use sqlx::SqlitePool;
use tauri::Emitter;
use uuid::Uuid;

use crate::acquisition::jobs::{AcquisitionJobs, JobHandle, JobProgress};
use crate::acquisition::{self, AcquisitionRequest};
use crate::custody::chain;
use crate::db::models::AnalysisResult;
use crate::error::ForensatorError;
use crate::events::{ForensicComplete, ForensicError, ForensicProgress};
use crate::forensic::hash as legacy_hash;
use crate::security;

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn start_disk_imaging(
    evidence_id: String,
    dest_path: String,
    imaging_format: Option<String>,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
    jobs: tauri::State<'_, AcquisitionJobs>,
    app_handle: tauri::AppHandle,
) -> std::result::Result<AnalysisResult, String> {
    let (context, evidence) = security::authorize_evidence_permission(
        &pool,
        &token,
        &evidence_id,
        Permission::AcquireEvidence,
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

    let resolved_source = security::authorize_read_path(&context, source_path)?;
    let resolved_destination = security::authorize_write_path(&context, &dest_path, false)?;

    let format = acquisition::ImagingFormat::parse(imaging_format.as_deref().unwrap_or("raw"))
        .map_err(|e| e.to_string())?;

    let current_state = EvidenceState::parse(&evidence.status).map_err(|e| e.to_string())?;
    current_state
        .require_transition(EvidenceState::Acquiring)
        .map_err(|e| {
            ForensatorError::Validation(format!(
                "la evidencia no puede pasar a ACQUIRING desde {}: {e}",
                evidence.status
            ))
            .to_string()
        })?;

    let analysis_id = Uuid::new_v4().to_string();
    let operation_id = chain::new_operation_id();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO analyses (id, evidence_id, module, status, started_at, operation_id)
         VALUES (?1, ?2, 'disk', 'running', ?3, ?4)",
    )
    .bind(&analysis_id)
    .bind(&evidence_id)
    .bind(&now)
    .bind(&operation_id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    sqlx::query("UPDATE evidences SET status = 'ACQUIRING', updated_at = ?1, operation_id = ?2 WHERE id = ?3")
        .bind(&now)
        .bind(&operation_id)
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
        "ACQUISITION_STARTED",
        Some(&format!(
            "formato {}: {} -> {}",
            format.as_str(),
            resolved_source.display(),
            resolved_destination.display()
        )),
        &operation_id,
        None,
    )
    .await
    .map_err(|e| e.to_string())?;

    let cancel = Arc::new(AtomicBool::new(false));
    let handle = JobHandle {
        owner_id: context.user.id.clone(),
        progress: Arc::new(std::sync::Mutex::new(JobProgress::default())),
        cancel: cancel.clone(),
    };
    jobs.insert(analysis_id.clone(), handle.clone());

    let request = AcquisitionRequest {
        source_path: resolved_source,
        destination_path: resolved_destination,
        format,
        case_id: evidence.case_id.clone(),
        case_number: evidence.item_number.clone(),
        evidence_id: evidence_id.clone(),
        operator_id: context.user.id.clone(),
        operator_name: context
            .user
            .full_name
            .clone()
            .unwrap_or_else(|| context.user.username.clone()),
        evidence_description: evidence
            .description
            .clone()
            .unwrap_or_else(|| evidence.item_number.clone()),
    };

    let signing_key = acquisition::load_signing_key().map_err(|e| e.to_string())?;
    let pool_clone = (*pool).clone();
    let app_clone = app_handle.clone();
    let analysis_for_task = analysis_id.clone();
    let evidence_for_task = evidence_id.clone();
    let case_for_task = evidence.case_id.clone();
    let actor_for_task = context.user.id.clone();
    let operation_for_task = operation_id.clone();
    let handle_for_task = handle.clone();
    let cancel_for_task = cancel.clone();

    tauri::async_runtime::spawn(async move {
        let progress_handle = handle_for_task.clone();
        let progress_app = app_clone.clone();
        let progress_id = analysis_for_task.clone();

        let join = tokio::task::spawn_blocking(move || {
            acquisition::execute(
                &request,
                &cancel_for_task,
                signing_key.as_ref(),
                &|processed, total| {
                    progress_handle.set_progress(processed, total);
                    let percent = total
                        .map(|value| {
                            if value > 0 {
                                ((processed as f64 / value as f64) * 100.0) as f32
                            } else {
                                0.0
                            }
                        })
                        .unwrap_or(0.0);
                    let _ = progress_app.emit(
                        "forensic-progress",
                        ForensicProgress::new(&progress_id, "disk_imaging")
                            .with_progress(percent, "adquiriendo imagen")
                            .with_bytes(processed, total.unwrap_or(0)),
                    );
                },
            )
        })
        .await;

        let completed_at = chrono::Utc::now().to_rfc3339();
        let outcome = match join {
            Ok(Ok(outcome)) => outcome,
            Ok(Err(error)) => {
                fail_job(
                    &pool_clone,
                    &app_clone,
                    &handle_for_task,
                    &analysis_for_task,
                    &evidence_for_task,
                    &case_for_task,
                    &actor_for_task,
                    &operation_for_task,
                    &error.to_string(),
                )
                .await;
                return;
            }
            Err(join_error) => {
                fail_job(
                    &pool_clone,
                    &app_clone,
                    &handle_for_task,
                    &analysis_for_task,
                    &evidence_for_task,
                    &case_for_task,
                    &actor_for_task,
                    &operation_for_task,
                    &format!("la tarea de adquisicion termino de forma anormal: {join_error}"),
                )
                .await;
                return;
            }
        };

        let manifest = &outcome.manifest;
        let signature_json = manifest
            .signature
            .as_ref()
            .and_then(|signature| serde_json::to_string(signature).ok());
        let manifest_json = match manifest.canonical_bytes() {
            Ok(bytes) => String::from_utf8_lossy(&bytes).to_string(),
            Err(error) => error.to_string(),
        };
        let manifest_hash = manifest.manifest_hash().unwrap_or_default();

        let insert = sqlx::query(
            "INSERT INTO acquisition_manifests
             (acquisition_id, case_id, evidence_id, operator_id, method, tool_name, tool_version,
              container_format, source_hash_sha256, destination_hash_sha256,
              destination_hash_sha512, verification_status, manifest_json, manifest_hash,
              manifest_path, signature_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
        )
        .bind(&manifest.acquisition_id)
        .bind(&manifest.case_id)
        .bind(&manifest.evidence_id)
        .bind(&manifest.operator_id)
        .bind(&manifest.acquisition_method)
        .bind(&manifest.tool.name)
        .bind(&manifest.tool.version)
        .bind(&manifest.destination.container_format)
        .bind(
            manifest
                .source_hash
                .as_ref()
                .map(|value| value.sha256.clone()),
        )
        .bind(&manifest.destination_hash.sha256)
        .bind(&manifest.destination_hash.sha512)
        .bind(format!("{:?}", manifest.verification_status).to_uppercase())
        .bind(&manifest_json)
        .bind(&manifest_hash)
        .bind(outcome.manifest_path.display().to_string())
        .bind(&signature_json)
        .bind(&completed_at)
        .execute(&pool_clone)
        .await;

        if let Err(error) = insert {
            fail_job(
                &pool_clone,
                &app_clone,
                &handle_for_task,
                &analysis_for_task,
                &evidence_for_task,
                &case_for_task,
                &actor_for_task,
                &operation_for_task,
                &format!("no se pudo registrar el manifiesto: {error}"),
            )
            .await;
            return;
        }

        let verified_label = format!("{:?}", manifest.verification_status).to_uppercase();
        let findings = serde_json::json!({
            "image_path": outcome.image_path.display().to_string(),
            "manifest_path": outcome.manifest_path.display().to_string(),
            "manifest_hash": manifest_hash,
            "format": manifest.destination.container_format,
            "tool": manifest.tool.name,
            "tool_version": manifest.tool.version,
            "source_sha256": manifest.source_hash.as_ref().map(|value| value.sha256.clone()),
            "destination_sha256": manifest.destination_hash.sha256,
            "destination_sha512": manifest.destination_hash.sha512,
            "size_bytes": manifest.destination.size_bytes,
            "verification_status": verified_label,
            "verification_method": manifest.verification_method,
            "known_limitations": manifest.known_limitations,
        });

        let _ = sqlx::query(
            "UPDATE analyses SET status = 'completed', completed_at = ?1, findings_json = ?2,
             report_excerpt = ?3 WHERE id = ?4",
        )
        .bind(&completed_at)
        .bind(findings.to_string())
        .bind(format!(
            "Adquisicion {} completada; verificacion: {verified_label}",
            manifest.destination.container_format
        ))
        .bind(&analysis_for_task)
        .execute(&pool_clone)
        .await;

        // Preserve any digest recorded at registration. Fill missing values from
        // the acquisition stream (typical for block devices, which cannot be
        // hashed safely at registration time).
        let _ = sqlx::query(
            "UPDATE evidences SET status = 'ACQUIRED', verification_status = ?1,
             acquisition_method = ?2, updated_at = ?3, operation_id = ?4,
             sha256_hash = COALESCE(sha256_hash, ?6),
             sha512_hash = COALESCE(sha512_hash, ?7),
             md5_hash = COALESCE(md5_hash, ?8),
             size_bytes = COALESCE(size_bytes, ?9)
             WHERE id = ?5",
        )
        .bind(&verified_label)
        .bind(&manifest.destination.container_format)
        .bind(&completed_at)
        .bind(&operation_for_task)
        .bind(&evidence_for_task)
        .bind(
            manifest
                .source_hash
                .as_ref()
                .map(|value| value.sha256.clone()),
        )
        .bind(
            manifest
                .source_hash
                .as_ref()
                .map(|value| value.sha512.clone()),
        )
        .bind(manifest.source_hash.as_ref().map(|value| value.md5.clone()))
        .bind(
            manifest
                .source_hash
                .as_ref()
                .map(|value| value.size_bytes as i64),
        )
        .execute(&pool_clone)
        .await;

        let _ = chain::record_evidence_event(
            &pool_clone,
            &case_for_task,
            &evidence_for_task,
            Some(&manifest.acquisition_id),
            &actor_for_task,
            "ACQUISITION_COMPLETED",
            Some(&format!(
                "imagen {} verificacion {}",
                outcome.image_path.display(),
                verified_label
            )),
            &operation_for_task,
            Some(findings.clone()),
        )
        .await;

        handle_for_task.complete("adquisicion completada");
        let _ = app_clone.emit(
            "forensic-complete",
            ForensicComplete::new(&analysis_for_task, "disk_imaging", "Adquisicion completada")
                .with_findings(findings),
        );
    });

    Ok(AnalysisResult {
        analysis_id,
        evidence_id,
        module: "disk".to_string(),
        status: "running".to_string(),
        message: "Adquisicion iniciada; el progreso se notifica por eventos".to_string(),
    })
}

#[allow(clippy::too_many_arguments)]
async fn fail_job(
    pool: &SqlitePool,
    app: &tauri::AppHandle,
    handle: &JobHandle,
    analysis_id: &str,
    evidence_id: &str,
    case_id: &str,
    actor_id: &str,
    operation_id: &str,
    error: &str,
) {
    let completed_at = chrono::Utc::now().to_rfc3339();
    let _ = sqlx::query(
        "UPDATE analyses SET status = 'failed', completed_at = ?1, error_message = ?2 WHERE id = ?3",
    )
    .bind(&completed_at)
    .bind(error)
    .bind(analysis_id)
    .execute(pool)
    .await;

    let _ = sqlx::query(
        "UPDATE evidences SET status = 'REGISTERED', updated_at = ?1
         WHERE id = ?2 AND status = 'ACQUIRING'",
    )
    .bind(&completed_at)
    .bind(evidence_id)
    .execute(pool)
    .await;

    let _ = chain::record_evidence_event(
        pool,
        case_id,
        evidence_id,
        None,
        actor_id,
        "ACQUISITION_FAILED",
        Some(error),
        operation_id,
        None,
    )
    .await;

    handle.fail(error);
    let _ = app.emit(
        "forensic-error",
        ForensicError::new(analysis_id, "disk_imaging", error),
    );
}

#[tauri::command]
pub async fn get_disk_imaging_progress(
    analysis_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
    jobs: tauri::State<'_, AcquisitionJobs>,
) -> std::result::Result<JobProgress, String> {
    let context = security::authenticate(&pool, &token).await?;
    let handle = jobs.get(&analysis_id).ok_or_else(|| {
        ForensatorError::NotFound("Trabajo de adquisicion no encontrado".to_string()).to_string()
    })?;

    if handle.owner_id != context.user.id
        && security::role_of(&context.user) != forensator_core::rbac::Role::Administrator
    {
        return Err(ForensatorError::Permission(
            "El trabajo pertenece a otro operador".to_string(),
        )
        .to_string());
    }

    Ok(handle.snapshot())
}

#[tauri::command]
pub async fn cancel_disk_imaging(
    analysis_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
    jobs: tauri::State<'_, AcquisitionJobs>,
) -> std::result::Result<(), String> {
    let context = security::authenticate(&pool, &token).await?;
    let handle = jobs.get(&analysis_id).ok_or_else(|| {
        ForensatorError::NotFound("Trabajo de adquisicion no encontrado".to_string()).to_string()
    })?;

    if handle.owner_id != context.user.id
        && security::role_of(&context.user) != forensator_core::rbac::Role::Administrator
    {
        return Err(ForensatorError::Permission(
            "El trabajo pertenece a otro operador".to_string(),
        )
        .to_string());
    }

    handle
        .cancel
        .store(true, std::sync::atomic::Ordering::SeqCst);
    handle.cancelled();
    Ok(())
}

/// Re-hashes an acquired artifact and compares it with the manifest value.
/// This is an independent check performed on demand.
#[tauri::command]
pub async fn verify_acquisition_manifest(
    acquisition_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<serde_json::Value, String> {
    let context = security::authenticate(&pool, &token).await?;
    let row: Option<(String, String, String)> = sqlx::query_as(
        "SELECT case_id, manifest_json, manifest_path FROM acquisition_manifests WHERE acquisition_id = ?1",
    )
    .bind(&acquisition_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let (case_id, manifest_json, _manifest_path) = row.ok_or_else(|| {
        ForensatorError::NotFound("Manifiesto de adquisicion no encontrado".to_string()).to_string()
    })?;

    security::authorize_case_permission(&pool, &token, &case_id, Permission::VerifyCustody).await?;

    let manifest: forensator_core::manifest::AcquisitionManifest =
        serde_json::from_str(&manifest_json)
            .map_err(|e| ForensatorError::Serialization(e).to_string())?;

    let path = std::path::Path::new(&manifest.destination.path);
    let verification = if path.exists() {
        match legacy_hash::compute_file_hashes(path).await {
            Ok((sha256, _md5)) => {
                let matches = sha256.eq_ignore_ascii_case(&manifest.destination_hash.sha256);
                serde_json::json!({
                    "acquisition_id": acquisition_id,
                    "status": if matches { "VERIFIED" } else { "FAILED" },
                    "expected_sha256": manifest.destination_hash.sha256,
                    "actual_sha256": sha256,
                    "signature_valid": manifest.verify_signature().unwrap_or(false),
                    "operator": context.user.username,
                    "checked_at": chrono::Utc::now().to_rfc3339(),
                })
            }
            Err(error) => serde_json::json!({
                "acquisition_id": acquisition_id,
                "status": "UNVERIFIED",
                "error": error.to_string(),
            }),
        }
    } else {
        serde_json::json!({
            "acquisition_id": acquisition_id,
            "status": "UNVERIFIED",
            "error": "el artefacto adquirido ya no existe en la ruta registrada",
        })
    };

    Ok(verification)
}
