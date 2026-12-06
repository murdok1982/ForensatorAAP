//! Dashboard metrics computed from real database state.

use forensator_core::rbac::{Permission, Role};
use serde::Serialize;
use sqlx::SqlitePool;

use crate::error::ForensatorError;
use crate::security;

#[derive(Debug, Clone, Serialize)]
pub struct DashboardMetrics {
    pub total_cases: i64,
    pub active_cases: i64,
    pub connected_devices: i64,
    pub analyses_in_progress: i64,
    pub completed_today: i64,
    pub evidences_processed: i64,
    pub pending_evidences: i64,
    pub critical_alerts: i64,
}

#[tauri::command]
pub async fn dashboard_metrics(
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<DashboardMetrics, String> {
    let context =
        security::authorize_global_permission(&pool, &token, Permission::ReadCase).await?;

    let is_admin = security::role_of(&context.user) == Role::Administrator;
    let user_id = context.user.id.clone();

    let case_filter = if is_admin {
        "1 = 1".to_string()
    } else {
        format!(
            "(c.examiner_id = '{uid}' OR c.created_by = '{uid}' OR EXISTS (
                SELECT 1 FROM case_members m
                WHERE m.case_id = c.id AND m.user_id = '{uid}' AND m.revoked_at IS NULL))",
            uid = user_id.replace('\'', "''")
        )
    };

    let total_cases: (i64,) = sqlx::query_as(&format!(
        "SELECT COUNT(*) FROM cases c WHERE c.deleted_at IS NULL AND {case_filter}"
    ))
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let active_cases: (i64,) = sqlx::query_as(&format!(
        "SELECT COUNT(*) FROM cases c
         WHERE c.deleted_at IS NULL AND c.status = 'in_progress' AND {case_filter}"
    ))
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let analyses_in_progress: (i64,) = sqlx::query_as(&format!(
        "SELECT COUNT(*) FROM analyses a
         JOIN evidences e ON e.id = a.evidence_id
         JOIN cases c ON c.id = e.case_id
         WHERE a.status = 'running' AND e.deleted_at IS NULL AND {case_filter}"
    ))
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let completed_today: (i64,) = sqlx::query_as(&format!(
        "SELECT COUNT(*) FROM analyses a
         JOIN evidences e ON e.id = a.evidence_id
         JOIN cases c ON c.id = e.case_id
         WHERE a.status = 'completed' AND date(a.completed_at) = date('now')
           AND e.deleted_at IS NULL AND {case_filter}"
    ))
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let evidences_processed: (i64,) = sqlx::query_as(&format!(
        "SELECT COUNT(*) FROM evidences e JOIN cases c ON c.id = e.case_id
         WHERE e.deleted_at IS NULL
           AND e.status IN ('ACQUIRED', 'ANALYZED', 'EXPORTED', 'ARCHIVED', 'SEALED')
           AND {case_filter}"
    ))
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let pending_evidences: (i64,) = sqlx::query_as(&format!(
        "SELECT COUNT(*) FROM evidences e JOIN cases c ON c.id = e.case_id
         WHERE e.deleted_at IS NULL
           AND e.status IN ('RECEIVED', 'REGISTERED', 'ACQUIRING')
           AND {case_filter}"
    ))
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let failed_analyses: (i64,) = sqlx::query_as(&format!(
        "SELECT COUNT(*) FROM analyses a
         JOIN evidences e ON e.id = a.evidence_id
         JOIN cases c ON c.id = e.case_id
         WHERE a.status = 'failed' AND e.deleted_at IS NULL AND {case_filter}"
    ))
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let failed_verifications: (i64,) = sqlx::query_as(&format!(
        "SELECT COUNT(*) FROM evidences e JOIN cases c ON c.id = e.case_id
         WHERE e.deleted_at IS NULL AND e.verification_status = 'FAILED' AND {case_filter}"
    ))
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let connected_devices = match crate::forensic::usb::detect_usb_devices().await {
        Ok(devices) => devices.len() as i64,
        Err(_) => 0,
    };

    Ok(DashboardMetrics {
        total_cases: total_cases.0,
        active_cases: active_cases.0,
        connected_devices,
        analyses_in_progress: analyses_in_progress.0,
        completed_today: completed_today.0,
        evidences_processed: evidences_processed.0,
        pending_evidences: pending_evidences.0,
        critical_alerts: failed_analyses.0 + failed_verifications.0,
    })
}
