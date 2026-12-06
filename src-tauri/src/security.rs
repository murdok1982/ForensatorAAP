use std::path::PathBuf;

use forensator_core::path::PathPolicy;
use forensator_core::rbac::{authorize_case, authorize_global, CaseAccess, Permission, Role};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;

use crate::db::models::{AuthSession, Evidence, User};
use crate::error::ForensatorError;

/// Authenticated request context. Every protected command must build one of
/// these from the presented bearer token; the UI is never trusted.
pub struct AuthContext {
    pub session: AuthSession,
    pub user: User,
}

pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn new_session_token() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}

pub fn role_of(user: &User) -> Role {
    Role::parse(&user.role).unwrap_or(Role::ReadOnly)
}

pub async fn authenticate(
    pool: &SqlitePool,
    token: &str,
) -> std::result::Result<AuthContext, String> {
    if token.trim().is_empty() {
        return Err(ForensatorError::Auth("Token de sesion requerido".to_string()).to_string());
    }

    let token_hash = hash_token(token);
    let session: Option<AuthSession> = sqlx::query_as::<_, AuthSession>(
        "SELECT id, user_id, token_hash, created_at, expires_at, last_seen_at, revoked_at
         FROM auth_sessions WHERE token_hash = ?1",
    )
    .bind(&token_hash)
    .fetch_optional(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let session = session
        .ok_or_else(|| ForensatorError::Auth("Token de sesion invalido".to_string()).to_string())?;

    if session.revoked_at.is_some() {
        return Err(ForensatorError::Auth("Sesion ha sido revocada".to_string()).to_string());
    }

    let now = chrono::Utc::now();
    let expires_at = chrono::DateTime::parse_from_rfc3339(&session.expires_at)
        .map(|value| value.with_timezone(&chrono::Utc))
        .map_err(|_| ForensatorError::Auth("Sesion con fecha invalida".to_string()).to_string())?;
    if expires_at <= now {
        return Err(ForensatorError::Auth("Sesion ha expirado".to_string()).to_string());
    }

    let user: Option<User> = sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, full_name, badge_number, agency, created_at,
                role, is_active, must_change_password, password_changed_at
         FROM users WHERE id = ?1",
    )
    .bind(&session.user_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let user =
        user.ok_or_else(|| ForensatorError::Auth("Usuario no encontrado".to_string()).to_string())?;

    if !user.is_active {
        return Err(ForensatorError::Auth("Cuenta desactivada".to_string()).to_string());
    }

    let _ = sqlx::query("UPDATE auth_sessions SET last_seen_at = ?1 WHERE id = ?2")
        .bind(now.to_rfc3339())
        .bind(&session.id)
        .execute(pool)
        .await;

    Ok(AuthContext { session, user })
}

pub async fn authorize_global_permission(
    pool: &SqlitePool,
    token: &str,
    permission: Permission,
) -> std::result::Result<AuthContext, String> {
    let context = authenticate(pool, token).await?;
    if authorize_global(role_of(&context.user), permission) {
        Ok(context)
    } else {
        Err(ForensatorError::Permission(format!(
            "El rol {} no tiene el permiso {}",
            context.user.role,
            permission.as_str()
        ))
        .to_string())
    }
}

pub async fn case_access(
    pool: &SqlitePool,
    context: &AuthContext,
    case_id: &str,
) -> std::result::Result<bool, String> {
    let case: Option<(String, Option<String>)> =
        sqlx::query_as("SELECT examiner_id, created_by FROM cases WHERE id = ?1")
            .bind(case_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| ForensatorError::Database(e).to_string())?;

    let (examiner_id, created_by) = case
        .ok_or_else(|| ForensatorError::NotFound("Caso no encontrado".to_string()).to_string())?;

    let is_owner =
        examiner_id == context.user.id || created_by.as_deref() == Some(context.user.id.as_str());

    let is_member = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM case_members
         WHERE case_id = ?1 AND user_id = ?2 AND revoked_at IS NULL",
    )
    .bind(case_id)
    .bind(&context.user.id)
    .fetch_one(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?
        > 0;

    Ok(authorize_case(
        CaseAccess {
            role: role_of(&context.user),
            is_member,
            is_case_owner: is_owner,
        },
        Permission::ReadCase,
    ))
}

/// Authorizes a permission over a specific case, enforcing both the role
/// permission and explicit case membership.
pub async fn authorize_case_permission(
    pool: &SqlitePool,
    token: &str,
    case_id: &str,
    permission: Permission,
) -> std::result::Result<AuthContext, String> {
    let context = authenticate(pool, token).await?;
    let role = role_of(&context.user);

    if role == Role::Administrator {
        return Ok(context);
    }

    if !authorize_global(role, permission) {
        return Err(ForensatorError::Permission(format!(
            "El rol {} no tiene el permiso {}",
            context.user.role,
            permission.as_str()
        ))
        .to_string());
    }

    let is_member = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM case_members
         WHERE case_id = ?1 AND user_id = ?2 AND revoked_at IS NULL",
    )
    .bind(case_id)
    .bind(&context.user.id)
    .fetch_one(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?
        > 0;

    let owner: Option<(String, Option<String>)> =
        sqlx::query_as("SELECT examiner_id, created_by FROM cases WHERE id = ?1")
            .bind(case_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| ForensatorError::Database(e).to_string())?;

    let (examiner_id, created_by) = owner
        .ok_or_else(|| ForensatorError::NotFound("Caso no encontrado".to_string()).to_string())?;

    let is_owner =
        examiner_id == context.user.id || created_by.as_deref() == Some(context.user.id.as_str());

    if !(is_member || is_owner) {
        return Err(ForensatorError::Permission(
            "El usuario no esta asignado a este caso".to_string(),
        )
        .to_string());
    }

    Ok(context)
}

pub async fn load_evidence(
    pool: &SqlitePool,
    evidence_id: &str,
) -> std::result::Result<Evidence, String> {
    let evidence = sqlx::query_as::<_, Evidence>("SELECT * FROM evidences WHERE id = ?1")
        .bind(evidence_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?
        .ok_or_else(|| {
            ForensatorError::NotFound("Evidencia no encontrada".to_string()).to_string()
        })?;
    Ok(evidence)
}

pub async fn authorize_evidence_permission(
    pool: &SqlitePool,
    token: &str,
    evidence_id: &str,
    permission: Permission,
) -> std::result::Result<(AuthContext, Evidence), String> {
    let evidence = load_evidence(pool, evidence_id).await?;
    let context = authorize_case_permission(pool, token, &evidence.case_id, permission).await?;
    Ok((context, evidence))
}

/// Appends a security event. Used for authentication, bootstrap and account
/// administration; these events are not attached to a case.
pub async fn record_event(
    pool: &SqlitePool,
    actor_id: Option<&str>,
    username: Option<&str>,
    action: &str,
    detail: &str,
) -> std::result::Result<(), String> {
    sqlx::query(
        "INSERT INTO security_events (id, actor_id, username, action, timestamp_utc, detail)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )
    .bind(uuid::Uuid::new_v4().to_string())
    .bind(actor_id)
    .bind(username)
    .bind(action)
    .bind(chrono::Utc::now().to_rfc3339())
    .bind(detail)
    .execute(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;
    Ok(())
}

/// Builds the path policy for the current operator. Write roots come from
/// `FORENSATOR_WRITE_ROOTS` (platform path list) and default to the application
/// data directory exported by the Tauri setup hook. Reads are unrestricted by
/// default but always canonicalized; sensitive artifacts require the
/// ACQUIRE_SENSITIVE_EVIDENCE permission.
pub fn path_policy(context: &AuthContext) -> PathPolicy {
    let read_roots: Vec<PathBuf> = std::env::var_os("FORENSATOR_READ_ROOTS")
        .map(|value| std::env::split_paths(&value).collect())
        .unwrap_or_default();

    let mut write_roots: Vec<PathBuf> = std::env::var_os("FORENSATOR_WRITE_ROOTS")
        .map(|value| std::env::split_paths(&value).collect())
        .unwrap_or_default();
    if let Some(data_dir) = std::env::var_os("FORENSATOR_DATA_DIR") {
        write_roots.push(PathBuf::from(data_dir));
    }

    let sensitive = forensator_core::rbac::role_allows(
        role_of(&context.user),
        Permission::AcquireSensitiveEvidence,
    );

    PathPolicy::new(read_roots, write_roots).with_sensitive_access(sensitive)
}

pub fn authorize_read_path(
    context: &AuthContext,
    path: &str,
) -> std::result::Result<PathBuf, String> {
    path_policy(context)
        .resolve_read(path)
        .map_err(|error| error.to_string())
}

pub fn authorize_write_path(
    context: &AuthContext,
    path: &str,
    overwrite: bool,
) -> std::result::Result<PathBuf, String> {
    path_policy(context)
        .resolve_write(path, overwrite)
        .map_err(|error| error.to_string())
}

pub fn authorize_write_directory(
    context: &AuthContext,
    path: &str,
) -> std::result::Result<PathBuf, String> {
    path_policy(context)
        .resolve_write_dir(path)
        .map_err(|error| error.to_string())
}
