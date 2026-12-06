use forensator_core::rbac::Permission;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::{Case, CaseAuditRow, CaseMember, NewCase, User};
use crate::error::ForensatorError;
use crate::security;

async fn fetch_case(pool: &SqlitePool, case_id: &str) -> std::result::Result<Case, String> {
    sqlx::query_as::<_, Case>("SELECT * FROM cases WHERE id = ?1")
        .bind(case_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?
        .ok_or_else(|| ForensatorError::NotFound("Caso no encontrado".to_string()).to_string())
}

#[tauri::command]
pub async fn list_cases(
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<Case>, String> {
    let context =
        security::authorize_global_permission(&pool, &token, Permission::ReadCase).await?;

    let is_admin = security::role_of(&context.user) == forensator_core::rbac::Role::Administrator;

    let cases = if is_admin {
        sqlx::query_as::<_, Case>(
            "SELECT * FROM cases WHERE deleted_at IS NULL ORDER BY created_at DESC",
        )
        .fetch_all(&*pool)
        .await
    } else {
        sqlx::query_as::<_, Case>(
            "SELECT DISTINCT c.* FROM cases c
             LEFT JOIN case_members m
               ON m.case_id = c.id AND m.user_id = ?1 AND m.revoked_at IS NULL
             WHERE c.deleted_at IS NULL
               AND (c.examiner_id = ?1 OR c.created_by = ?1 OR m.user_id IS NOT NULL)
             ORDER BY c.created_at DESC",
        )
        .bind(&context.user.id)
        .fetch_all(&*pool)
        .await
    }
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(cases)
}

#[tauri::command]
pub async fn get_case(
    case_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Case, String> {
    security::authorize_case_permission(&pool, &token, &case_id, Permission::ReadCase).await?;
    fetch_case(&pool, &case_id).await
}

#[tauri::command]
pub async fn create_case(
    data: NewCase,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Case, String> {
    let context =
        security::authorize_global_permission(&pool, &token, Permission::CreateCase).await?;

    let case_number = data.case_number.trim().to_string();
    let title = data.title.trim().to_string();
    if case_number.is_empty() || title.is_empty() {
        return Err(ForensatorError::Validation(
            "El numero de caso y el titulo son obligatorios".to_string(),
        )
        .to_string());
    }

    let priority = data.priority.unwrap_or_else(|| "medium".to_string());
    if !["low", "medium", "high", "critical"].contains(&priority.as_str()) {
        return Err(ForensatorError::Validation("Prioridad no valida".to_string()).to_string());
    }

    let id = Uuid::new_v4().to_string();
    let operation_id = chain::new_operation_id();
    let now = chrono::Utc::now().to_rfc3339();

    let case = Case {
        id: id.clone(),
        case_number,
        title,
        description: data.description.clone(),
        examiner_id: context.user.id.clone(),
        status: "open".to_string(),
        priority: Some(priority),
        created_at: now.clone(),
        updated_at: now.clone(),
        closed_at: None,
        deleted_at: None,
        legal_hold: false,
        archived_at: None,
        created_by: Some(context.user.id.clone()),
    };

    let mut transaction = pool
        .begin()
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    sqlx::query(
        "INSERT INTO cases
         (id, case_number, title, description, examiner_id, status, priority,
          created_at, updated_at, created_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
    )
    .bind(&case.id)
    .bind(&case.case_number)
    .bind(&case.title)
    .bind(&case.description)
    .bind(&case.examiner_id)
    .bind(&case.status)
    .bind(&case.priority)
    .bind(&case.created_at)
    .bind(&case.updated_at)
    .bind(&case.created_by)
    .execute(&mut *transaction)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    sqlx::query(
        "INSERT INTO case_members (case_id, user_id, case_role, granted_by, granted_at)
         VALUES (?1, ?2, 'EXAMINER', ?2, ?3)",
    )
    .bind(&case.id)
    .bind(&context.user.id)
    .bind(&now)
    .execute(&mut *transaction)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    transaction
        .commit()
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    // Case audit events use their own case_id column. The old implementation
    // wrote a case id into custody_chain.evidence_id, violating its foreign key.
    chain::record_case_event(
        &pool,
        &case.id,
        &context.user.id,
        "CASE_CREATED",
        Some("case created"),
        &operation_id,
        Some(serde_json::json!({
            "case_number": case.case_number,
            "title": case.title,
        })),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(case)
}

#[tauri::command]
pub async fn update_case_status(
    case_id: String,
    status: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Case, String> {
    let allowed_statuses = ["open", "in_progress", "closed", "archived"];
    if !allowed_statuses.contains(&status.as_str()) {
        return Err(ForensatorError::Validation(format!("Estado no valido: {status}")).to_string());
    }

    let permission = if status == "archived" {
        Permission::ArchiveCase
    } else {
        Permission::ModifyCase
    };
    let context = security::authorize_case_permission(&pool, &token, &case_id, permission).await?;

    let now = chrono::Utc::now().to_rfc3339();
    let closed_at = if status == "closed" {
        Some(now.clone())
    } else {
        None
    };
    let archived_at = if status == "archived" {
        Some(now.clone())
    } else {
        None
    };

    sqlx::query(
        "UPDATE cases SET status = ?1, updated_at = ?2, closed_at = ?3, archived_at = ?4
         WHERE id = ?5 AND deleted_at IS NULL",
    )
    .bind(&status)
    .bind(&now)
    .bind(&closed_at)
    .bind(&archived_at)
    .bind(&case_id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_case_event(
        &pool,
        &case_id,
        &context.user.id,
        "CASE_STATUS_CHANGED",
        Some(&format!("status changed to {status}")),
        &chain::new_operation_id(),
        Some(serde_json::json!({ "new_status": status })),
    )
    .await
    .map_err(|e| e.to_string())?;

    fetch_case(&pool, &case_id).await
}

/// Soft delete only. Case rows and their audit trail are preserved. Legal hold
/// always wins; there is no hard-delete command.
#[tauri::command]
pub async fn delete_case(
    case_id: String,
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

    let context =
        security::authorize_case_permission(&pool, &token, &case_id, Permission::SoftDeleteCase)
            .await?;

    let case = fetch_case(&pool, &case_id).await?;
    if case.legal_hold {
        return Err(ForensatorError::Validation(
            "El caso tiene retencion legal activa; no se puede eliminar".to_string(),
        )
        .to_string());
    }

    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query(
        "UPDATE cases SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
    )
    .bind(&now)
    .bind(&case_id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_case_event(
        &pool,
        &case_id,
        &context.user.id,
        "CASE_SOFT_DELETED",
        Some(&reason),
        &chain::new_operation_id(),
        None,
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn set_case_legal_hold(
    case_id: String,
    enabled: bool,
    reason: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<(), String> {
    let context =
        security::authorize_case_permission(&pool, &token, &case_id, Permission::ModifyCase)
            .await?;

    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query("UPDATE cases SET legal_hold = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(enabled)
        .bind(&now)
        .bind(&case_id)
        .execute(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_case_event(
        &pool,
        &case_id,
        &context.user.id,
        "CASE_LEGAL_HOLD_CHANGED",
        Some(&reason),
        &chain::new_operation_id(),
        Some(serde_json::json!({ "enabled": enabled })),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn add_case_member(
    case_id: String,
    user_id: String,
    case_role: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<(), String> {
    let context =
        security::authorize_case_permission(&pool, &token, &case_id, Permission::ManageUsers)
            .await?;

    if !["EXAMINER", "ANALYST", "AUDITOR", "READ_ONLY", "SUPERVISOR"].contains(&case_role.as_str())
    {
        return Err(ForensatorError::Validation("Rol de caso no valido".to_string()).to_string());
    }

    let user: Option<(String,)> =
        sqlx::query_as("SELECT id FROM users WHERE id = ?1 AND is_active = 1")
            .bind(&user_id)
            .fetch_optional(&*pool)
            .await
            .map_err(|e| ForensatorError::Database(e).to_string())?;
    if user.is_none() {
        return Err(ForensatorError::NotFound("Usuario no encontrado".to_string()).to_string());
    }

    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO case_members (case_id, user_id, case_role, granted_by, granted_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(case_id, user_id) DO UPDATE SET
             case_role = excluded.case_role,
             granted_by = excluded.granted_by,
             granted_at = excluded.granted_at,
             revoked_at = NULL",
    )
    .bind(&case_id)
    .bind(&user_id)
    .bind(&case_role)
    .bind(&context.user.id)
    .bind(&now)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_case_event(
        &pool,
        &case_id,
        &context.user.id,
        "CASE_MEMBER_ADDED",
        Some("case membership granted"),
        &chain::new_operation_id(),
        Some(serde_json::json!({ "user_id": user_id, "case_role": case_role })),
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn list_case_members(
    case_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<CaseMember>, String> {
    security::authorize_case_permission(&pool, &token, &case_id, Permission::ReadCase).await?;
    let members = sqlx::query_as::<_, CaseMember>(
        "SELECT case_id, user_id, case_role, granted_by, granted_at, revoked_at
         FROM case_members WHERE case_id = ?1 ORDER BY granted_at ASC",
    )
    .bind(&case_id)
    .fetch_all(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;
    Ok(members)
}

#[derive(serde::Serialize)]
pub struct CaseAuditReport {
    pub events: Vec<CaseAuditRow>,
    pub valid: bool,
    pub head_hash: Option<String>,
    pub errors: Vec<String>,
}

#[tauri::command]
pub async fn list_case_audit(
    case_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<CaseAuditReport, String> {
    security::authorize_case_permission(&pool, &token, &case_id, Permission::ViewAudit).await?;
    let events = chain::get_case_event_rows(&pool, &case_id)
        .await
        .map_err(|e| e.to_string())?;
    let verification = chain::verify_case_audit(&pool, &case_id)
        .await
        .map_err(|e| e.to_string())?;
    Ok(CaseAuditReport {
        events,
        valid: verification.valid,
        head_hash: verification.head_hash,
        errors: verification.errors,
    })
}

#[tauri::command]
pub async fn list_users(
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<User>, String> {
    security::authorize_global_permission(&pool, &token, Permission::ManageUsers).await?;
    let users = sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, full_name, badge_number, agency, created_at,
                role, is_active, must_change_password, password_changed_at
         FROM users ORDER BY created_at ASC",
    )
    .fetch_all(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;
    Ok(users)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn create_user(
    username: String,
    password: String,
    full_name: String,
    role: String,
    badge_number: Option<String>,
    agency: Option<String>,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<User, String> {
    let context =
        security::authorize_global_permission(&pool, &token, Permission::ManageUsers).await?;

    if forensator_core::rbac::Role::parse(&role).is_none() {
        return Err(ForensatorError::Validation("Rol no valido".to_string()).to_string());
    }
    let username = username.trim().to_string();
    if username.len() < 3 || username.len() > 64 || full_name.trim().is_empty() {
        return Err(ForensatorError::Validation(
            "Usuario o nombre completo no validos".to_string(),
        )
        .to_string());
    }
    if password.chars().count() < 12 {
        return Err(ForensatorError::Validation(
            "La contrasena debe tener al menos 12 caracteres".to_string(),
        )
        .to_string());
    }

    let exists = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users WHERE username = ?1")
        .bind(&username)
        .fetch_one(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;
    if exists > 0 {
        return Err(ForensatorError::Validation("El usuario ya existe".to_string()).to_string());
    }

    let password_hash = bcrypt::hash(&password, 12).map_err(|e| {
        ForensatorError::Auth(format!("Error al proteger contrasena: {e}")).to_string()
    })?;
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO users
         (id, username, password_hash, full_name, badge_number, agency, created_at,
          role, is_active, must_change_password, password_changed_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1, 1, NULL)",
    )
    .bind(&id)
    .bind(&username)
    .bind(&password_hash)
    .bind(full_name.trim())
    .bind(&badge_number)
    .bind(&agency)
    .bind(&now)
    .bind(&role)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    security::record_event(
        &pool,
        Some(&context.user.id),
        Some(&context.user.username),
        "USER_CREATED",
        &format!("username={username} role={role}"),
    )
    .await?;

    sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, full_name, badge_number, agency, created_at,
                role, is_active, must_change_password, password_changed_at
         FROM users WHERE id = ?1",
    )
    .bind(&id)
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())
}
