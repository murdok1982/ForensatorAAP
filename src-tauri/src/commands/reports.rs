use forensator_core::canonical::to_canonical_bytes;
use forensator_core::manifest::{AcquisitionManifest, VerificationStatus};
use forensator_core::rbac::Permission;
use forensator_core::signing::KeyPair;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::{Analysis, CustodyRecord, Evidence, Report};
use crate::error::{ForensatorError, Result};
use crate::forensic::hash;
use crate::reports;
use crate::security;

const REPORT_VERSION: &str = "1.0";

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn generate_report(
    case_id: String,
    report_type: String,
    output_dir: Option<String>,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Report, String> {
    let context =
        security::authorize_case_permission(&pool, &token, &case_id, Permission::ExportReport)
            .await?;

    let allowed_types = ["technical", "executive"];
    if !allowed_types.contains(&report_type.as_str()) {
        return Err(ForensatorError::Validation(format!(
            "Tipo de informe no valido: {report_type}"
        ))
        .to_string());
    }

    let output_dir = output_dir.unwrap_or_else(|| {
        std::env::var("FORENSATOR_DATA_DIR")
            .map(|dir| format!("{dir}/reports"))
            .unwrap_or_else(|_| String::new())
    });
    if output_dir.trim().is_empty() {
        return Err(ForensatorError::Validation(
            "No hay directorio de informes configurado".to_string(),
        )
        .to_string());
    }

    let output_directory = security::authorize_write_directory(&context, &output_dir)?;
    tokio::fs::create_dir_all(&output_directory)
        .await
        .map_err(|e| {
            ForensatorError::Report(format!("No se pudo crear el directorio: {e}")).to_string()
        })?;

    let case = sqlx::query_as::<_, crate::db::models::Case>(
        "SELECT * FROM cases WHERE id = ?1 AND deleted_at IS NULL",
    )
    .bind(&case_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?
    .ok_or_else(|| ForensatorError::NotFound("Caso no encontrado".to_string()).to_string())?;

    let examiner = sqlx::query_as::<_, crate::db::models::User>(
        "SELECT id, username, password_hash, full_name, badge_number, agency, created_at,
                role, is_active, must_change_password, password_changed_at
         FROM users WHERE id = ?1",
    )
    .bind(&case.examiner_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?
    .ok_or_else(|| ForensatorError::NotFound("Examinador no encontrado".to_string()).to_string())?;

    let evidences = sqlx::query_as::<_, Evidence>(
        "SELECT * FROM evidences WHERE case_id = ?1 AND deleted_at IS NULL ORDER BY acquired_at ASC",
    )
    .bind(&case_id)
    .fetch_all(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let mut all_custody_records = Vec::new();
    let mut custody_verification = Vec::new();
    for evidence in &evidences {
        let records = chain::get_custody_chain(&pool, &evidence.id)
            .await
            .map_err(|e| e.to_string())?;
        all_custody_records.extend(records);

        let verification = chain::verify_chain_detailed(&pool, &evidence.id)
            .await
            .map_err(|e| e.to_string())?;
        custody_verification.push(serde_json::json!({
            "evidence_id": evidence.id,
            "valid": verification.valid,
            "events_checked": verification.events_checked,
            "head_hash": verification.head_hash,
            "errors": verification.errors,
        }));
    }

    let case_audit = chain::verify_case_audit(&pool, &case_id)
        .await
        .map_err(|e| e.to_string())?;

    let mut all_analyses = Vec::new();
    for evidence in &evidences {
        let analyses = sqlx::query_as::<_, Analysis>(
            "SELECT * FROM analyses WHERE evidence_id = ?1 ORDER BY started_at ASC",
        )
        .bind(&evidence.id)
        .fetch_all(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;
        all_analyses.extend(analyses);
    }

    let acquisition_manifests: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT acquisition_id, manifest_hash, verification_status
         FROM acquisition_manifests WHERE case_id = ?1 ORDER BY created_at ASC",
    )
    .bind(&case_id)
    .fetch_all(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let mut limitations: Vec<String> = Vec::new();
    for evidence in &evidences {
        if evidence.verification_status != "VERIFIED" {
            limitations.push(format!(
                "la evidencia {} no tiene una verificacion de integridad satisfactoria ({})",
                evidence.item_number, evidence.verification_status
            ));
        }
    }
    if !case_audit.valid {
        limitations.push(
            "la cadena de auditoria del caso no supera la verificacion de integridad".to_string(),
        );
    }
    for entry in &custody_verification {
        if entry["valid"].as_bool() != Some(true) {
            limitations.push(format!(
                "la cadena de custodia de la evidencia {} no supera la verificacion",
                entry["evidence_id"].as_str().unwrap_or("desconocida")
            ));
        }
    }
    if limitations.is_empty() {
        limitations
            .push("no se registraron limitaciones adicionales durante la generacion".to_string());
    }

    let report_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let report_status = if case.status == "closed" {
        "FINAL"
    } else {
        "DRAFT"
    };

    let evidences_json: Vec<serde_json::Value> = evidences
        .iter()
        .map(|evidence| {
            serde_json::json!({
                "item_number": evidence.item_number,
                "description": evidence.description,
                "source_type": evidence.source_type,
                "acquisition_method": evidence.acquisition_method,
                "sha256_hash": evidence.sha256_hash,
                "sha512_hash": evidence.sha512_hash,
                "md5_hash": evidence.md5_hash,
                "size_bytes": evidence.size_bytes,
                "acquired_at": evidence.acquired_at,
                "status": evidence.status,
                "verification_status": evidence.verification_status,
            })
        })
        .collect();

    let custody_json: Vec<serde_json::Value> = all_custody_records
        .iter()
        .map(|record| {
            serde_json::json!({
                "action": record.action,
                "timestamp": record.timestamp,
                "actor_id": record.actor_id,
                "location": record.location,
                "notes": record.notes,
                "previous_hash": record.previous_hash,
                "current_hash": record.current_hash,
            })
        })
        .collect();

    let analyses_json: Vec<serde_json::Value> = all_analyses
        .iter()
        .map(|analysis| {
            let findings: Option<serde_json::Value> = analysis
                .findings_json
                .as_ref()
                .and_then(|value| serde_json::from_str(value).ok());
            serde_json::json!({
                "module": analysis.module,
                "status": analysis.status,
                "started_at": analysis.started_at,
                "completed_at": analysis.completed_at,
                "error_message": analysis.error_message,
                "report_excerpt": analysis.report_excerpt,
                "findings": findings,
            })
        })
        .collect();

    let template_data = serde_json::json!({
        "case_number": case.case_number,
        "title": case.title,
        "examiner_name": examiner.full_name.as_deref().unwrap_or(&examiner.username),
        "agency": examiner.agency.as_deref().unwrap_or("N/A"),
        "created_at": case.created_at,
        "report_date": now,
        "status": case.status,
        "priority": case.priority.as_deref().unwrap_or("medium"),
        "report_version": REPORT_VERSION,
        "report_status": report_status,
        "executive_summary": format!(
            "Investigacion forense digital para el caso {}. Se registraron {} evidencia(s) y {} analisis.",
            case.case_number,
            evidences.len(),
            all_analyses.len()
        ),
        "evidences": evidences_json,
        "custody_records": custody_json,
        "analyses": analyses_json,
        "conclusions": "Las conclusiones deben interpretarse junto con las limitaciones declaradas y las referencias a artefactos. Este informe no sustituye la revision del examinador responsable.",
        "limitations": limitations.join(" "),
    });

    let html_name = format!("report_{}_{}.html", case.case_number, report_id);
    let pdf_name = format!("report_{}_{}.pdf", case.case_number, report_id);
    let html_path = security::authorize_write_path(
        &context,
        &output_directory.join(&html_name).display().to_string(),
        false,
    )?;
    let pdf_path = security::authorize_write_path(
        &context,
        &output_directory.join(&pdf_name).display().to_string(),
        false,
    )?;

    reports::html::generate_html_report(
        &template_data,
        &report_type,
        &html_path.display().to_string(),
    )
    .await
    .map_err(|e| e.to_string())?;

    reports::pdf::generate_pdf_report(&template_data, &pdf_path.display().to_string())
        .await
        .map_err(|e| e.to_string())?;

    let html_hash = hash::compute_file_sha256(&html_path)
        .await
        .map_err(|e| e.to_string())?;
    let pdf_hash = hash::compute_file_sha256(&pdf_path)
        .await
        .map_err(|e| e.to_string())?;
    let html_size = tokio::fs::metadata(&html_path)
        .await
        .map_err(|e| e.to_string())?
        .len();
    let pdf_size = tokio::fs::metadata(&pdf_path)
        .await
        .map_err(|e| e.to_string())?
        .len();

    let evidence_hashes: Vec<serde_json::Value> = evidences
        .iter()
        .map(|evidence| {
            serde_json::json!({
                "evidence_id": evidence.id,
                "sha256": evidence.sha256_hash,
                "sha512": evidence.sha512_hash,
            })
        })
        .collect();

    let mut manifest = serde_json::json!({
        "manifest_version": "1.0",
        "report_id": report_id,
        "case_id": case_id,
        "case_number": case.case_number,
        "report_type": report_type,
        "report_version": REPORT_VERSION,
        "report_status": report_status,
        "generated_at": now,
        "generated_by": context.user.id,
        "artifacts": [
            {
                "type": "html",
                "path": html_path.display().to_string(),
                "sha256": html_hash,
                "size_bytes": html_size,
            },
            {
                "type": "pdf",
                "path": pdf_path.display().to_string(),
                "sha256": pdf_hash,
                "size_bytes": pdf_size,
            }
        ],
        "evidence_hashes": evidence_hashes,
        "acquisition_manifests": acquisition_manifests
            .iter()
            .map(|(id, hash, status)| serde_json::json!({
                "acquisition_id": id,
                "manifest_hash": hash,
                "verification_status": status,
            }))
            .collect::<Vec<_>>(),
        "custody": custody_verification,
        "case_audit": {
            "valid": case_audit.valid,
            "events_checked": case_audit.events_checked,
            "head_hash": case_audit.head_hash,
            "errors": case_audit.errors,
        },
        "limitations": limitations,
    });

    if let Ok(Some(keys)) = load_signing_key() {
        let unsigned = to_canonical_bytes(&manifest).map_err(|e| e.to_string())?;
        let signature = keys.sign(&unsigned, &context.user.username, &now);
        manifest["signature"] = serde_json::to_value(signature).map_err(|e| e.to_string())?;
    }

    let manifest_bytes = to_canonical_bytes(&manifest).map_err(|e| e.to_string())?;
    let manifest_hash = {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(&manifest_bytes);
        hex::encode(hasher.finalize())
    };

    let manifest_name = format!("report_{}_{}.manifest.json", case.case_number, report_id);
    let manifest_path = security::authorize_write_path(
        &context,
        &output_directory.join(&manifest_name).display().to_string(),
        false,
    )?;
    tokio::fs::write(&manifest_path, &manifest_bytes)
        .await
        .map_err(|e| {
            ForensatorError::Report(format!("No se pudo escribir el manifiesto: {e}")).to_string()
        })?;

    let content = serde_json::json!({
        "report_version": REPORT_VERSION,
        "report_status": report_status,
        "manifest_path": manifest_path.display().to_string(),
        "manifest_hash": manifest_hash,
        "html_sha256": html_hash,
        "pdf_sha256": pdf_hash,
        "limitations": limitations,
    });

    let report = Report {
        id: report_id.clone(),
        case_id: case_id.clone(),
        report_type: report_type.clone(),
        title: format!(
            "Informe {} - {}",
            if report_type == "technical" {
                "Tecnico"
            } else {
                "Ejecutivo"
            },
            case.title
        ),
        content_json: Some(content.to_string()),
        pdf_path: Some(pdf_path.display().to_string()),
        html_path: Some(html_path.display().to_string()),
        generated_at: now.clone(),
        generated_by: context.user.id.clone(),
        manifest_path: Some(manifest_path.display().to_string()),
        report_hash: Some(html_hash.clone()),
        manifest_hash: Some(manifest_hash.clone()),
        status: report_status.to_string(),
        report_version: REPORT_VERSION.to_string(),
    };

    let mut transaction = pool
        .begin()
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    sqlx::query(
        "INSERT INTO reports
         (id, case_id, report_type, title, content_json, pdf_path, html_path, generated_at,
          generated_by, manifest_path, report_hash, manifest_hash, status, report_version)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
    )
    .bind(&report.id)
    .bind(&report.case_id)
    .bind(&report.report_type)
    .bind(&report.title)
    .bind(&report.content_json)
    .bind(&report.pdf_path)
    .bind(&report.html_path)
    .bind(&report.generated_at)
    .bind(&report.generated_by)
    .bind(&report.manifest_path)
    .bind(&report.report_hash)
    .bind(&report.manifest_hash)
    .bind(&report.status)
    .bind(&report.report_version)
    .execute(&mut *transaction)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    for (artifact_type, path, sha256, size) in [
        ("html", &html_path, &html_hash, html_size),
        ("pdf", &pdf_path, &pdf_hash, pdf_size),
        (
            "manifest",
            &manifest_path,
            &manifest_hash,
            manifest_bytes.len() as u64,
        ),
    ] {
        sqlx::query(
            "INSERT INTO report_artifacts (id, report_id, artifact_type, path, sha256, size_bytes, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&report_id)
        .bind(artifact_type)
        .bind(path.display().to_string())
        .bind(sha256)
        .bind(size as i64)
        .bind(&now)
        .execute(&mut *transaction)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;
    }

    transaction
        .commit()
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_case_event(
        &pool,
        &case_id,
        &context.user.id,
        "REPORT_GENERATED",
        Some(&format!("informe {report_type} {report_status}")),
        &chain::new_operation_id(),
        Some(serde_json::json!({
            "report_id": report_id,
            "manifest_hash": manifest_hash,
            "html_sha256": html_hash,
            "pdf_sha256": pdf_hash,
        })),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(report)
}

fn load_signing_key() -> Result<Option<KeyPair>> {
    let Some(path) = std::env::var_os("FORENSATOR_SIGNING_KEY") else {
        return Ok(None);
    };
    KeyPair::load_private_key(std::path::Path::new(&path))
        .map(Some)
        .map_err(|e| ForensatorError::Validation(format!("clave de firma no utilizable: {e}")))
}

#[tauri::command]
pub async fn list_reports(
    case_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<Report>, String> {
    security::authorize_case_permission(&pool, &token, &case_id, Permission::ReadCase).await?;

    let reports = sqlx::query_as::<_, Report>(
        "SELECT * FROM reports WHERE case_id = ?1 ORDER BY generated_at DESC",
    )
    .bind(&case_id)
    .fetch_all(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(reports)
}

#[tauri::command]
pub async fn get_custody_chain(
    evidence_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<CustodyRecord>, String> {
    security::authorize_evidence_permission(&pool, &token, &evidence_id, Permission::ReadCase)
        .await?;

    chain::get_custody_chain(&pool, &evidence_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn verify_custody_integrity(
    evidence_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<bool, String> {
    security::authorize_evidence_permission(&pool, &token, &evidence_id, Permission::VerifyCustody)
        .await?;

    chain::verify_chain_integrity(&pool, &evidence_id)
        .await
        .map_err(|e| e.to_string())
}

/// Verifies a generated report against its signed manifest. The manifest is the
/// source of truth; the report itself never contains its own final hash.
#[tauri::command]
pub async fn verify_report_integrity(
    report_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<serde_json::Value, String> {
    let report: Option<(String, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT case_id, manifest_path, manifest_hash FROM reports WHERE id = ?1")
            .bind(&report_id)
            .fetch_optional(&*pool)
            .await
            .map_err(|e| ForensatorError::Database(e).to_string())?;

    let (case_id, manifest_path, manifest_hash) = report.ok_or_else(|| {
        ForensatorError::NotFound("Informe no encontrado".to_string()).to_string()
    })?;

    security::authorize_case_permission(&pool, &token, &case_id, Permission::VerifyCustody).await?;

    let Some(manifest_path) = manifest_path else {
        return Ok(serde_json::json!({
            "report_id": report_id,
            "status": "UNVERIFIED",
            "error": "el informe no tiene manifiesto de integridad",
        }));
    };

    let bytes = tokio::fs::read(&manifest_path).await.map_err(|e| {
        ForensatorError::Report(format!("No se pudo leer el manifiesto: {e}")).to_string()
    })?;

    let computed_manifest_hash = {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        hex::encode(hasher.finalize())
    };

    let manifest: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|e| ForensatorError::Serialization(e).to_string())?;

    let mut artifacts_ok = true;
    let mut artifacts = Vec::new();
    if let Some(items) = manifest["artifacts"].as_array() {
        for item in items {
            if let Some(path) = item["path"].as_str() {
                match hash::compute_file_sha256(std::path::Path::new(path)).await {
                    Ok(actual) => {
                        let expected = item["sha256"].as_str().unwrap_or("");
                        let matches = actual.eq_ignore_ascii_case(expected);
                        artifacts_ok &= matches;
                        artifacts.push(serde_json::json!({
                            "path": path,
                            "expected_sha256": expected,
                            "actual_sha256": actual,
                            "matches": matches,
                        }));
                    }
                    Err(error) => {
                        artifacts_ok = false;
                        artifacts.push(serde_json::json!({
                            "path": path,
                            "error": error.to_string(),
                        }));
                    }
                }
            }
        }
    }

    let manifest_matches = manifest_hash
        .as_deref()
        .map(|expected| expected.eq_ignore_ascii_case(&computed_manifest_hash))
        .unwrap_or(false);

    let signature_valid = manifest
        .get("signature")
        .and_then(|signature| signature.get("public_key_hex"))
        .and_then(|_| {
            // Reconstruct the unsigned payload by removing the signature.
            let mut unsigned = manifest.clone();
            if let Some(object) = unsigned.as_object_mut() {
                object.remove("signature");
            }
            let payload = to_canonical_bytes(&unsigned).ok()?;
            let public_key = manifest["signature"]["public_key_hex"].as_str()?;
            let signature_hex = manifest["signature"]["signature_hex"].as_str()?;
            forensator_core::signing::verify(public_key, &payload, signature_hex).ok()
        })
        .unwrap_or(false);

    let status = if manifest_matches && artifacts_ok && signature_valid {
        "VERIFIED"
    } else if manifest_matches && artifacts_ok {
        "UNSIGNED"
    } else {
        "FAILED"
    };

    Ok(serde_json::json!({
        "report_id": report_id,
        "status": status,
        "manifest_hash_expected": manifest_hash,
        "manifest_hash_computed": computed_manifest_hash,
        "manifest_matches": manifest_matches,
        "artifacts": artifacts,
        "signature_valid": signature_valid,
        "acquisition_manifest_count": manifest["acquisition_manifests"].as_array().map(|items| items.len()).unwrap_or(0),
        "checked_at": chrono::Utc::now().to_rfc3339(),
    }))
}

/// Helper used by the queue view: reports that are not yet final.
pub fn is_final(report: &Report) -> bool {
    report.status == "FINAL"
}

pub fn verification_label(status: VerificationStatus) -> &'static str {
    match status {
        VerificationStatus::Verified => "VERIFIED",
        VerificationStatus::Unverified => "UNVERIFIED",
        VerificationStatus::Failed => "FAILED",
    }
}

pub fn acquisition_manifest_is_signed(manifest: &AcquisitionManifest) -> bool {
    manifest.signature.is_some()
}
