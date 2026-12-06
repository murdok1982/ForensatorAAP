use chrono::{Duration, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::db::models::{LoginResponse, User};
use crate::error::ForensatorError;
use crate::security;

const MAX_FAILED_ATTEMPTS: i64 = 5;
const LOCKOUT_WINDOW_MINUTES: i64 = 15;
const SESSION_HOURS: i64 = 8;
const BCRYPT_COST: u32 = 12;
const MIN_PASSWORD_LENGTH: usize = 12;

// Serializes authentication attempts so the lockout counter cannot be raced by
// concurrent logins. A desktop application has a single process, so a process
// wide mutex is sufficient; a multi-process deployment would need a database
// level lock instead.
static LOGIN_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static BOOTSTRAP_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(serde::Serialize)]
pub struct BootstrapStatus {
    pub bootstrap_required: bool,
    pub active_administrators: i64,
}

#[tauri::command]
pub async fn bootstrap_status(
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<BootstrapStatus, String> {
    let active_administrators = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM users WHERE role = 'ADMINISTRATOR' AND is_active = 1",
    )
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(BootstrapStatus {
        bootstrap_required: active_administrators == 0,
        active_administrators,
    })
}

fn validate_password(password: &str, username: &str) -> std::result::Result<(), String> {
    if password.chars().count() < MIN_PASSWORD_LENGTH {
        return Err(ForensatorError::Validation(format!(
            "La contrasena debe tener al menos {MIN_PASSWORD_LENGTH} caracteres"
        ))
        .to_string());
    }
    if password.to_lowercase().contains(&username.to_lowercase()) {
        return Err(ForensatorError::Validation(
            "La contrasena no puede contener el nombre de usuario".to_string(),
        )
        .to_string());
    }
    let has_letter = password.chars().any(|c| c.is_alphabetic());
    let has_digit_or_symbol = password.chars().any(|c| !c.is_alphabetic());
    if !has_letter || !has_digit_or_symbol {
        return Err(ForensatorError::Validation(
            "La contrasena debe combinar letras con numeros o simbolos".to_string(),
        )
        .to_string());
    }
    Ok(())
}

async fn record_security_event(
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
    .bind(Uuid::new_v4().to_string())
    .bind(actor_id)
    .bind(username)
    .bind(action)
    .bind(Utc::now().to_rfc3339())
    .bind(detail)
    .execute(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn bootstrap_administrator(
    username: String,
    password: String,
    full_name: String,
    badge_number: Option<String>,
    agency: Option<String>,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<LoginResponse, String> {
    let _guard = BOOTSTRAP_LOCK.lock().await;

    let username = username.trim().to_string();
    if username.len() < 3 || username.len() > 64 {
        return Err(ForensatorError::Validation(
            "El nombre de usuario debe tener entre 3 y 64 caracteres".to_string(),
        )
        .to_string());
    }
    if full_name.trim().is_empty() {
        return Err(
            ForensatorError::Validation("El nombre completo es obligatorio".to_string())
                .to_string(),
        );
    }
    validate_password(&password, &username)?;

    let active_administrators = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM users WHERE role = 'ADMINISTRATOR' AND is_active = 1",
    )
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    if active_administrators > 0 {
        return Err(ForensatorError::Auth(
            "El sistema ya tiene un administrador activo; use el inicio de sesion".to_string(),
        )
        .to_string());
    }

    let exists = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users WHERE username = ?1")
        .bind(&username)
        .fetch_one(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;
    if exists > 0 {
        return Err(
            ForensatorError::Validation("Ese nombre de usuario ya existe".to_string()).to_string(),
        );
    }

    let password_hash = bcrypt::hash(&password, BCRYPT_COST).map_err(|e| {
        ForensatorError::Auth(format!("No se pudo proteger la contrasena: {e}")).to_string()
    })?;

    let user_id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    let mut transaction = pool
        .begin()
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    sqlx::query(
        "INSERT INTO users
         (id, username, password_hash, full_name, badge_number, agency, created_at,
          role, is_active, must_change_password, password_changed_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'ADMINISTRATOR', 1, 0, ?7)",
    )
    .bind(&user_id)
    .bind(&username)
    .bind(&password_hash)
    .bind(full_name.trim())
    .bind(&badge_number)
    .bind(&agency)
    .bind(&now)
    .execute(&mut *transaction)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    sqlx::query(
        "INSERT INTO app_settings (key, value, updated_at) VALUES ('bootstrap_completed', '1', ?1)
         ON CONFLICT(key) DO UPDATE SET value = '1', updated_at = excluded.updated_at",
    )
    .bind(&now)
    .execute(&mut *transaction)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    transaction
        .commit()
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    record_security_event(
        &pool,
        Some(&user_id),
        Some(&username),
        "ADMINISTRATOR_BOOTSTRAPPED",
        "first administrator created without default credentials",
    )
    .await?;

    let session = create_session(&pool, &user_id, &now).await?;
    let user = load_user(&pool, &user_id).await?;

    Ok(LoginResponse {
        user,
        token: session,
    })
}

async fn load_user(pool: &SqlitePool, user_id: &str) -> std::result::Result<User, String> {
    sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, full_name, badge_number, agency, created_at,
                role, is_active, must_change_password, password_changed_at
         FROM users WHERE id = ?1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?
    .ok_or_else(|| ForensatorError::NotFound("Usuario no encontrado".to_string()).to_string())
}

async fn create_session(
    pool: &SqlitePool,
    user_id: &str,
    now: &str,
) -> std::result::Result<String, String> {
    let token = security::new_session_token();
    let token_hash = security::hash_token(&token);
    let expires_at = (Utc::now() + Duration::hours(SESSION_HOURS)).to_rfc3339();

    sqlx::query(
        "INSERT INTO auth_sessions (id, user_id, token_hash, created_at, expires_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(user_id)
    .bind(&token_hash)
    .bind(now)
    .bind(&expires_at)
    .execute(pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(token)
}

#[tauri::command]
pub async fn login(
    username: String,
    password: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<LoginResponse, String> {
    let _guard = LOGIN_LOCK.lock().await;

    let username = username.trim().to_string();
    if username.is_empty() || password.is_empty() {
        return Err(ForensatorError::Auth("Credenciales invalidas".to_string()).to_string());
    }

    let now = Utc::now();
    let window_start = (now - Duration::minutes(LOCKOUT_WINDOW_MINUTES)).to_rfc3339();

    let failed_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM login_attempts
         WHERE username = ?1 AND attempted_at > ?2 AND success = 0",
    )
    .bind(&username)
    .bind(&window_start)
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    if failed_count >= MAX_FAILED_ATTEMPTS {
        record_security_event(
            &pool,
            None,
            Some(&username),
            "LOGIN_BLOCKED",
            "lockout window active",
        )
        .await?;
        return Err(ForensatorError::Auth(format!(
            "Cuenta bloqueada temporalmente. Espere {LOCKOUT_WINDOW_MINUTES} minutos."
        ))
        .to_string());
    }

    let user: Option<User> = sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, full_name, badge_number, agency, created_at,
                role, is_active, must_change_password, password_changed_at
         FROM users WHERE username = ?1",
    )
    .bind(&username)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    // Perform a bcrypt verification even for unknown users so that response
    // time does not reveal whether the account exists.
    let (user, valid) = match user {
        Some(user) => {
            let valid = bcrypt::verify(&password, &user.password_hash).unwrap_or(false);
            (Some(user), valid)
        }
        None => {
            let dummy = "$2b$12$jfGJ9oD4.sUye72PXNFcp.rLv0GgRJC3WggmoJerBuqoJNEt7MuJ.";
            let _ = bcrypt::verify(&password, dummy);
            (None, false)
        }
    };

    if !valid {
        // Awaited on purpose: losing this write breaks the lockout control.
        sqlx::query(
            "INSERT INTO login_attempts (username, attempted_at, success) VALUES (?1, ?2, 0)",
        )
        .bind(&username)
        .bind(now.to_rfc3339())
        .execute(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

        let _ = record_security_event(
            &pool,
            None,
            Some(&username),
            "LOGIN_FAILED",
            "invalid credentials",
        )
        .await;

        return Err(ForensatorError::Auth("Credenciales invalidas".to_string()).to_string());
    }

    let user = user.expect("valid credentials require an existing user");
    if !user.is_active {
        sqlx::query(
            "INSERT INTO login_attempts (username, attempted_at, success) VALUES (?1, ?2, 0)",
        )
        .bind(&username)
        .bind(now.to_rfc3339())
        .execute(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;
        let _ = record_security_event(
            &pool,
            Some(&user.id),
            Some(&username),
            "LOGIN_INACTIVE_ACCOUNT",
            "account disabled",
        )
        .await;
        return Err(ForensatorError::Auth("Credenciales invalidas".to_string()).to_string());
    }

    sqlx::query("INSERT INTO login_attempts (username, attempted_at, success) VALUES (?1, ?2, 1)")
        .bind(&username)
        .bind(now.to_rfc3339())
        .execute(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    // Revoke expired sessions for this user before issuing a new one.
    sqlx::query(
        "UPDATE auth_sessions SET revoked_at = ?1
         WHERE user_id = ?2 AND revoked_at IS NULL AND expires_at <= ?1",
    )
    .bind(now.to_rfc3339())
    .bind(&user.id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let token = create_session(&pool, &user.id, &now.to_rfc3339()).await?;

    record_security_event(
        &pool,
        Some(&user.id),
        Some(&username),
        "LOGIN_SUCCEEDED",
        "session issued",
    )
    .await?;

    Ok(LoginResponse { user, token })
}

#[tauri::command]
pub async fn logout(
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<(), String> {
    let token_hash = security::hash_token(&token);
    sqlx::query(
        "UPDATE auth_sessions SET revoked_at = ?1
         WHERE token_hash = ?2 AND revoked_at IS NULL",
    )
    .bind(Utc::now().to_rfc3339())
    .bind(&token_hash)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn get_current_user(
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<User, String> {
    let context = security::authenticate(&pool, &token).await?;
    Ok(context.user)
}

#[tauri::command]
pub async fn change_password(
    current_password: String,
    new_password: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<(), String> {
    let context = security::authenticate(&pool, &token).await?;

    let valid = bcrypt::verify(&current_password, &context.user.password_hash).map_err(|e| {
        ForensatorError::Auth(format!("Error al verificar contrasena: {e}")).to_string()
    })?;
    if !valid {
        record_security_event(
            &pool,
            Some(&context.user.id),
            Some(&context.user.username),
            "PASSWORD_CHANGE_FAILED",
            "current password mismatch",
        )
        .await?;
        return Err(
            ForensatorError::Auth("La contrasena actual no es correcta".to_string()).to_string(),
        );
    }

    validate_password(&new_password, &context.user.username)?;

    let password_hash = bcrypt::hash(&new_password, BCRYPT_COST).map_err(|e| {
        ForensatorError::Auth(format!("No se pudo proteger la contrasena: {e}")).to_string()
    })?;
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "UPDATE users SET password_hash = ?1, must_change_password = 0, password_changed_at = ?2
         WHERE id = ?3",
    )
    .bind(&password_hash)
    .bind(&now)
    .bind(&context.user.id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    // Revoke every other session for this user.
    sqlx::query(
        "UPDATE auth_sessions SET revoked_at = ?1
         WHERE user_id = ?2 AND id <> ?3 AND revoked_at IS NULL",
    )
    .bind(&now)
    .bind(&context.user.id)
    .bind(&context.session.id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    record_security_event(
        &pool,
        Some(&context.user.id),
        Some(&context.user.username),
        "PASSWORD_CHANGED",
        "password rotated; other sessions revoked",
    )
    .await?;

    Ok(())
}
