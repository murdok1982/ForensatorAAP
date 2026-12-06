//! Alerts are *derived* from real analysis and integrity state. They are not
//! stored as fabricated notifications; only the read/unread acknowledgement is
//! persisted per user.

use forensator_core::rbac::Role;
use serde::Serialize;
use sqlx::SqlitePool;

use crate::error::ForensatorError;
use crate::security;

#[derive(Debug, Clone, Serialize)]
pub struct ForensicAlert {
    pub id: String,
    pub r#type: String,
    pub title: String,
    pub message: String,
    pub timestamp: String,
    pub read: bool,
    pub related_entity_id: Option<String>,
    pub related_entity_type: Option<String>,
}

#[tauri::command]
pub async fn list_alerts(
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<ForensicAlert>, String> {
    let context = security::authorize_global_permission(
        &pool,
        &token,
        forensator_core::rbac::Permission::ReadCase,
    )
    .await?;

    let is_admin = security::role_of(&context.user) == Role::Administrator;
    let user_id = context.user.id.clone();

    let failed: Vec<(String, String, String, Option<String>, String)> = if is_admin {
        sqlx::query_as(
            "SELECT a.id, a.module, e.item_number, a.error_message, COALESCE(a.completed_at, a.started_at, '')
             FROM analyses a JOIN evidences e ON e.id = a.evidence_id
             WHERE a.status = 'failed' AND e.deleted_at IS NULL
             ORDER BY a.started_at DESC LIMIT 100",
        )
        .fetch_all(&*pool)
        .await
    } else {
        sqlx::query_as(
            "SELECT a.id, a.module, e.item_number, a.error_message, COALESCE(a.completed_at, a.started_at, '')
             FROM analyses a
             JOIN evidences e ON e.id = a.evidence_id
             JOIN cases c ON c.id = e.case_id
             LEFT JOIN case_members m ON m.case_id = c.id AND m.user_id = ?1 AND m.revoked_at IS NULL
             WHERE a.status = 'failed' AND e.deleted_at IS NULL
               AND (c.examiner_id = ?1 OR c.created_by = ?1 OR m.user_id IS NOT NULL)
             ORDER BY a.started_at DESC LIMIT 100",
        )
        .bind(&user_id)
        .fetch_all(&*pool)
        .await
    }
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let unverified: Vec<(String, String, String, String)> = if is_admin {
        sqlx::query_as(
            "SELECT e.id, e.item_number, e.verification_status, COALESCE(e.updated_at, e.acquired_at)
             FROM evidences e WHERE e.deleted_at IS NULL AND e.verification_status <> 'VERIFIED'
             ORDER BY e.acquired_at DESC LIMIT 100",
        )
        .fetch_all(&*pool)
        .await
    } else {
        sqlx::query_as(
            "SELECT e.id, e.item_number, e.verification_status, COALESCE(e.updated_at, e.acquired_at)
             FROM evidences e
             JOIN cases c ON c.id = e.case_id
             LEFT JOIN case_members m ON m.case_id = c.id AND m.user_id = ?1 AND m.revoked_at IS NULL
             WHERE e.deleted_at IS NULL AND e.verification_status <> 'VERIFIED'
               AND (c.examiner_id = ?1 OR c.created_by = ?1 OR m.user_id IS NOT NULL)
             ORDER BY e.acquired_at DESC LIMIT 100",
        )
        .bind(&user_id)
        .fetch_all(&*pool)
        .await
    }
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let read_rows: Vec<(String,)> =
        sqlx::query_as("SELECT alert_id FROM alert_reads WHERE user_id = ?1")
            .bind(&user_id)
            .fetch_all(&*pool)
            .await
            .map_err(|e| ForensatorError::Database(e).to_string())?;
    let read_set: std::collections::HashSet<String> =
        read_rows.into_iter().map(|(id,)| id).collect();

    let mut alerts = Vec::new();
    for (analysis_id, module, item_number, error, timestamp) in failed {
        let alert_id = format!("analysis:{analysis_id}");
        alerts.push(ForensicAlert {
            read: read_set.contains(&alert_id),
            id: alert_id,
            r#type: "error".to_string(),
            title: format!("Analisis {module} fallido"),
            message: format!(
                "La evidencia {item_number} tiene un analisis fallido: {}",
                error.unwrap_or_else(|| "sin detalle".to_string())
            ),
            timestamp,
            related_entity_id: Some(analysis_id),
            related_entity_type: Some("analysis".to_string()),
        });
    }
    for (evidence_id, item_number, status, timestamp) in unverified {
        let alert_id = format!("evidence:{evidence_id}");
        alerts.push(ForensicAlert {
            read: read_set.contains(&alert_id),
            id: alert_id,
            r#type: "warning".to_string(),
            title: "Integridad sin verificar".to_string(),
            message: format!(
                "La evidencia {item_number} tiene estado de verificacion {status}; no se debe presentar como verificada."
            ),
            timestamp,
            related_entity_id: Some(evidence_id),
            related_entity_type: Some("evidence".to_string()),
        });
    }

    alerts.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    Ok(alerts)
}

#[tauri::command]
pub async fn mark_alert_read(
    alert_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<(), String> {
    let context = security::authenticate(&pool, &token).await?;
    sqlx::query(
        "INSERT INTO alert_reads (alert_id, user_id, read_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(alert_id, user_id) DO UPDATE SET read_at = excluded.read_at",
    )
    .bind(&alert_id)
    .bind(&context.user.id)
    .bind(chrono::Utc::now().to_rfc3339())
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;
    Ok(())
}
