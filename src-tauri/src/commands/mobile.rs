use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::AnalysisResult;
use crate::error::ForensatorError;
use crate::forensic::mobile;
use crate::security;

#[tauri::command]
pub async fn start_mobile_extraction(
    evidence_id: String,
    device_type: String,
    device_id: Option<String>,
    output_dir: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<AnalysisResult, String> {
    let session = security::validate_session(&*pool, &token).await?;

    security::validate_evidence_path(&output_dir)?;
    let analysis_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO analyses (id, evidence_id, module, status, started_at) VALUES (?1, ?2, ?3, ?4, ?5)"
    )
    .bind(&analysis_id)
    .bind(&evidence_id)
    .bind("mobile")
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
        Some(&format!("Mobile extraction started for {} device", device_type)),
    )
    .await
    .map_err(|e| e.to_string())?;

    let result = match device_type.as_str() {
        "android" => {
            let dev_id = device_id.ok_or_else(|| {
                ForensatorError::Validation("Device ID required for Android extraction".to_string()).to_string()
            })?;

            let categories = vec!["sms", "contacts", "calls", "photos", "apps"];
            mobile::extract_android_data(&dev_id, &output_dir, &categories)
                .await
                .map_err(|e| e.to_string())?
        }
        "ios" => {
            let udid = device_id.ok_or_else(|| {
                ForensatorError::Validation("UDID required for iOS extraction".to_string()).to_string()
            })?;

            mobile::extract_ios_data(&udid, &output_dir)
                .await
                .map_err(|e| e.to_string())?
        }
        _ => {
            return Err(ForensatorError::Validation(format!("Unsupported device type: {}", device_type)).to_string());
        }
    };

    let completed_at = chrono::Utc::now().to_rfc3339();
    let findings = serde_json::to_value(&result)
        .map_err(|e| ForensatorError::Serialization(e).to_string())?;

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

    chain::record_custody_action(
        &*pool,
        &evidence_id,
        "analyzed",
        &session.user_id,
        None,
        Some(&format!(
            "Mobile extraction completed. {} items extracted in categories: {:?}",
            result.items_extracted, result.categories
        )),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(AnalysisResult {
        analysis_id,
        evidence_id,
        module: "mobile".to_string(),
        status: "completed".to_string(),
        message: format!(
            "Mobile extraction completed. {} items extracted via {}.",
            result.items_extracted, result.extraction_type
        ),
    })
}

#[tauri::command]
pub async fn detect_mobile_devices(
    device_type: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<mobile::MobileDevice>, String> {
    security::validate_session(&*pool, &token).await?;

    match device_type.as_str() {
        "android" => mobile::detect_android_devices().await.map_err(|e| e.to_string()),
        "ios" => mobile::detect_ios_devices().await.map_err(|e| e.to_string()),
        _ => Err(format!("Unsupported device type: {}", device_type)),
    }
}
