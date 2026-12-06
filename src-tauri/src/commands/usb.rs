use forensator_core::rbac::Permission;
use sqlx::SqlitePool;

use crate::forensic::usb;
use crate::security;

#[tauri::command]
pub async fn detect_usb_devices(
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<usb::USBDevice>, String> {
    security::authorize_global_permission(&pool, &token, Permission::AnalyzeEvidence).await?;
    usb::detect_usb_devices().await.map_err(|e| e.to_string())
}
