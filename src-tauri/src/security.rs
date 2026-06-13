use sqlx::SqlitePool;
use std::path::{Path, Component};

use crate::db::models::Session;
use crate::error::ForensatorError;

pub async fn validate_session(
    pool: &SqlitePool,
    token: &str,
) -> std::result::Result<Session, String> {
    if token.is_empty() {
        return Err(ForensatorError::Auth("Token de sesion requerido".to_string()).to_string());
    }

    let session: Option<Session> = sqlx::query_as::<_, Session>(
        "SELECT id, user_id, token, created_at, expires_at, revoked_at FROM sessions WHERE token = ?1"
    )
    .bind(token)
    .fetch_optional(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let session = session.ok_or_else(|| {
        ForensatorError::Auth("Token de sesion invalido".to_string()).to_string()
    })?;

    if session.revoked_at.is_some() {
        return Err(ForensatorError::Auth("Sesion ha sido revocada".to_string()).to_string());
    }

    let now = chrono::Utc::now().to_rfc3339();
    if session.expires_at < now {
        return Err(ForensatorError::Auth("Sesion ha expirado".to_string()).to_string());
    }

    Ok(session)
}

pub fn validate_path_traversal(path: &str, allowed_roots: &[&str]) -> std::result::Result<(), String> {
    let path_obj = Path::new(path);

    let canonical = if path_obj.is_absolute() {
        path_obj.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| ForensatorError::Validation(format!("No se puede resolver ruta: {}", e)).to_string())?
            .join(path_obj)
    };

    let canonical_str = canonical.to_string_lossy().to_lowercase();

    for root in allowed_roots {
        let root_lower = root.to_lowercase();
        if canonical_str.starts_with(&root_lower) {
            return Ok(());
        }
    }

    for component in path_obj.components() {
        match component {
            Component::ParentDir => {
                return Err(ForensatorError::Validation(
                    format!("Ruta contiene secuencia de traversing: {}", path)
                ).to_string());
            }
            _ => {}
        }
    }

    Ok(())
}

pub fn validate_no_shell_injection(input: &str) -> std::result::Result<(), String> {
    let dangerous_chars = [';', '&', '|', '`', '$', '(', ')', '{', '}', '<', '>', '\n', '\r'];
    for ch in dangerous_chars {
        if input.contains(ch) {
            return Err(ForensatorError::Validation(
                format!("Input contiene caracteres no permitidos: '{}'", ch)
            ).to_string());
        }
    }
    Ok(())
}

pub fn validate_evidence_path(path: &str) -> std::result::Result<(), String> {
    validate_no_shell_injection(path)?;

    if path.contains('\'') || path.contains('"') {
        return Err(ForensatorError::Validation(
            "Ruta contiene caracteres de quoted no permitidos".to_string()
        ).to_string());
    }

    let blocked_paths = [
        "windows\\system32\\config\\sam",
        "windows\\system32\\config\\security",
        "windows\\system32\\config\\software",
        "windows\\system32\\config\\system",
        "windows\\system32\\config\\default",
        "/etc/shadow",
        "/etc/master.passwd",
        "/etc/sudoers",
    ];

    let path_lower = path.to_lowercase();
    for blocked in &blocked_paths {
        if path_lower.contains(blocked) {
            return Err(ForensatorError::Validation(
                "Acceso a ruta sensible del sistema no permitido".to_string()
            ).to_string());
        }
    }

    Ok(())
}
