use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::AnalysisResult;
use crate::error::ForensatorError;
use crate::forensic::{file_carving, browser, encryption, anti_forensics};
use crate::security;

#[tauri::command]
pub async fn start_extraction_techniques(
    evidence_id: String,
    technique: String,
    source_path: String,
    output_dir: Option<String>,
    offset: Option<u64>,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<AnalysisResult, String> {
    let session = security::validate_session(&*pool, &token).await?;
    security::validate_evidence_path(&source_path)?;

    let analysis_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO analyses (id, evidence_id, module, status, started_at) VALUES (?1, ?2, ?3, ?4, ?5)"
    )
    .bind(&analysis_id)
    .bind(&evidence_id)
    .bind(&technique)
    .bind("running")
    .bind(&now)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_custody_action(
        &*pool, &evidence_id, "analyzed", &session.user_id, None,
        Some(&format!("Extraction technique '{}' started on {}", technique, source_path)),
    )
    .await
    .map_err(|e| e.to_string())?;

    let result_json = match technique.as_str() {
        "file_carving" => {
            let out = output_dir.ok_or_else(|| ForensatorError::Validation("output_dir required for file_carving".to_string()).to_string())?;
            security::validate_evidence_path(&out)?;
            let result = file_carving::carve_with_photorec(&source_path, &out).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        "signature_carving" => {
            let out = output_dir.ok_or_else(|| ForensatorError::Validation("output_dir required for signature_carving".to_string()).to_string())?;
            security::validate_evidence_path(&out)?;
            let sigs = file_carving::default_signatures();
            let result = file_carving::carve_by_signatures(&source_path, &out, &sigs).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        "browser_chrome" => {
            let result = browser::analyze_chrome(&source_path).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        "browser_firefox" => {
            let result = browser::analyze_firefox(&source_path).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        "encryption_detection" => {
            let result = encryption::detect_encryption(&source_path).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        "veracrypt_detection" => {
            let result = encryption::detect_veracrypt(&source_path).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        "timestomping_detection" => {
            let off = offset.unwrap_or(0);
            let result = anti_forensics::detect_timestomping(&source_path, off).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        "ads_detection" => {
            let off = offset.unwrap_or(0);
            let result = anti_forensics::detect_alternate_data_streams(&source_path, off).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        "file_slack_analysis" => {
            let off = offset.unwrap_or(0);
            let result = anti_forensics::analyze_file_slack(&source_path, off).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        "unallocated_analysis" => {
            let off = offset.unwrap_or(0);
            let result = anti_forensics::analyze_unallocated_space(&source_path, off).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        "steganography_detection" => {
            let result = anti_forensics::detect_steganography(&source_path).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        "data_wiping_detection" => {
            let off = offset.unwrap_or(0);
            let result = anti_forensics::detect_data_wiping(&source_path, off).await.map_err(|e| e.to_string())?;
            serde_json::to_value(&result).map_err(|e| ForensatorError::Serialization(e).to_string())?
        }
        _ => {
            return Err(ForensatorError::Validation(format!("Técnica no soportada: {}", technique)).to_string());
        }
    };

    let completed_at = chrono::Utc::now().to_rfc3339();
    let msg = format!("Técnica '{}' completada exitosamente.", technique);

    sqlx::query(
        "UPDATE analyses SET status = ?1, completed_at = ?2, findings_json = ?3, report_excerpt = ?4 WHERE id = ?5"
    )
    .bind("completed")
    .bind(&completed_at)
    .bind(&result_json.to_string())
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
        module: technique,
        status: "completed".to_string(),
        message: msg,
    })
}
