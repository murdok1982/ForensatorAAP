//! Dashboard metrics computed from real database state.
//!
//! All queries are static SQL strings with bound parameters. The SQLx 0.9
//! `SqlSafeStr` requirement prevents the previous string-built filter.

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
    // An empty scope user means "all cases" for administrators. A UUID never
    // equals the empty string, so this cannot widen a normal user's scope.
    let scope_user = if is_admin {
        String::new()
    } else {
        context.user.id.clone()
    };

    let total_cases: (i64,) = sqlx::query_as(concat!(
        "SELECT COUNT(*) FROM cases c WHERE c.deleted_at IS NULL AND ",
        "(?1 = '' OR c.examiner_id = ?1 OR c.created_by = ?1 OR EXISTS (",
        "SELECT 1 FROM case_members m WHERE m.case_id = c.id AND m.user_id = ?1 AND m.revoked_at IS NULL))"
    ))
    .bind(&scope_user)
    .fetch_one(pool.inner())
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let active_cases: (i64,) = sqlx::query_as(concat!(
        "SELECT COUNT(*) FROM cases c WHERE c.deleted_at IS NULL AND c.status = 'in_progress' AND ",
        "(?1 = '' OR c.examiner_id = ?1 OR c.created_by = ?1 OR EXISTS (",
        "SELECT 1 FROM case_members m WHERE m.case_id = c.id AND m.user_id = ?1 AND m.revoked_at IS NULL))"
    ))
    .bind(&scope_user)
    .fetch_one(pool.inner())
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let analyses_in_progress: (i64,) = sqlx::query_as(concat!(
        "SELECT COUNT(*) FROM analyses a JOIN evidences e ON e.id = a.evidence_id ",
        "JOIN cases c ON c.id = e.case_id WHERE a.status = 'running' AND e.deleted_at IS NULL AND ",
        "(?1 = '' OR c.examiner_id = ?1 OR c.created_by = ?1 OR EXISTS (",
        "SELECT 1 FROM case_members m WHERE m.case_id = c.id AND m.user_id = ?1 AND m.revoked_at IS NULL))"
    ))
    .bind(&scope_user)
    .fetch_one(pool.inner())
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let completed_today: (i64,) = sqlx::query_as(concat!(
        "SELECT COUNT(*) FROM analyses a JOIN evidences e ON e.id = a.evidence_id ",
        "JOIN cases c ON c.id = e.case_id WHERE a.status = 'completed' ",
        "AND date(a.completed_at) = date('now') AND e.deleted_at IS NULL AND ",
        "(?1 = '' OR c.examiner_id = ?1 OR c.created_by = ?1 OR EXISTS (",
        "SELECT 1 FROM case_members m WHERE m.case_id = c.id AND m.user_id = ?1 AND m.revoked_at IS NULL))"
    ))
    .bind(&scope_user)
    .fetch_one(pool.inner())
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let evidences_processed: (i64,) = sqlx::query_as(concat!(
        "SELECT COUNT(*) FROM evidences e JOIN cases c ON c.id = e.case_id ",
        "WHERE e.deleted_at IS NULL AND e.status IN ('ACQUIRED','ANALYZED','EXPORTED','ARCHIVED','SEALED') AND ",
        "(?1 = '' OR c.examiner_id = ?1 OR c.created_by = ?1 OR EXISTS (",
        "SELECT 1 FROM case_members m WHERE m.case_id = c.id AND m.user_id = ?1 AND m.revoked_at IS NULL))"
    ))
    .bind(&scope_user)
    .fetch_one(pool.inner())
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let pending_evidences: (i64,) = sqlx::query_as(concat!(
        "SELECT COUNT(*) FROM evidences e JOIN cases c ON c.id = e.case_id ",
        "WHERE e.deleted_at IS NULL AND e.status IN ('RECEIVED','REGISTERED','ACQUIRING') AND ",
        "(?1 = '' OR c.examiner_id = ?1 OR c.created_by = ?1 OR EXISTS (",
        "SELECT 1 FROM case_members m WHERE m.case_id = c.id AND m.user_id = ?1 AND m.revoked_at IS NULL))"
    ))
    .bind(&scope_user)
    .fetch_one(pool.inner())
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let failed_analyses: (i64,) = sqlx::query_as(concat!(
        "SELECT COUNT(*) FROM analyses a JOIN evidences e ON e.id = a.evidence_id ",
        "JOIN cases c ON c.id = e.case_id WHERE a.status = 'failed' AND e.deleted_at IS NULL AND ",
        "(?1 = '' OR c.examiner_id = ?1 OR c.created_by = ?1 OR EXISTS (",
        "SELECT 1 FROM case_members m WHERE m.case_id = c.id AND m.user_id = ?1 AND m.revoked_at IS NULL))"
    ))
    .bind(&scope_user)
    .fetch_one(pool.inner())
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let failed_verifications: (i64,) = sqlx::query_as(concat!(
        "SELECT COUNT(*) FROM evidences e JOIN cases c ON c.id = e.case_id ",
        "WHERE e.deleted_at IS NULL AND e.verification_status = 'FAILED' AND ",
        "(?1 = '' OR c.examiner_id = ?1 OR c.created_by = ?1 OR EXISTS (",
        "SELECT 1 FROM case_members m WHERE m.case_id = c.id AND m.user_id = ?1 AND m.revoked_at IS NULL))"
    ))
    .bind(&scope_user)
    .fetch_one(pool.inner())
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
