use chrono::{Duration, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::db::models::{LoginResponse, Session, User};
use crate::error::ForensatorError;

const MAX_FAILED_ATTEMPTS: i64 = 5;
const LOCKOUT_WINDOW_MINUTES: i64 = 15;

#[tauri::command]
pub async fn login(
    username: String,
    password: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<LoginResponse, String> {
    let now = Utc::now();
    let window_start = (now - Duration::minutes(LOCKOUT_WINDOW_MINUTES)).to_rfc3339();

    let failed_count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM login_attempts WHERE username = ?1 AND attempted_at > ?2 AND success = 0"
    )
    .bind(&username)
    .bind(&window_start)
    .fetch_one(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    if failed_count.0 >= MAX_FAILED_ATTEMPTS {
        return Err(ForensatorError::Auth(
            format!("Cuenta bloqueada temporalmente. Demasiados intentos fallidos. Espere {} minutos.", LOCKOUT_WINDOW_MINUTES)
        ).to_string());
    }

    let user: Option<User> = sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, full_name, badge_number, agency, created_at FROM users WHERE username = ?1"
    )
    .bind(&username)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let user = user.ok_or_else(|| {
        record_failed_attempt(&pool, &username, &now);
        ForensatorError::Auth("Invalid credentials".to_string()).to_string()
    })?;

    let valid = bcrypt::verify(&password, &user.password_hash)
        .map_err(|e| ForensatorError::Auth(format!("Password verification error: {}", e)).to_string())?;

    if !valid {
        record_failed_attempt(&pool, &username, &now);
        return Err(ForensatorError::Auth("Invalid credentials".to_string()).to_string());
    }

    sqlx::query(
        "INSERT INTO login_attempts (username, attempted_at, success) VALUES (?1, ?2, 1)"
    )
    .bind(&username)
    .bind(now.to_rfc3339())
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let token = Uuid::new_v4().to_string();
    let session_id = Uuid::new_v4().to_string();
    let expires_at = now + Duration::hours(8);

    sqlx::query(
        "INSERT INTO sessions (id, user_id, token, created_at, expires_at) VALUES (?1, ?2, ?3, ?4, ?5)"
    )
    .bind(&session_id)
    .bind(&user.id)
    .bind(&token)
    .bind(now.to_rfc3339())
    .bind(expires_at.to_rfc3339())
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(LoginResponse { user, token })
}

fn record_failed_attempt(pool: &SqlitePool, username: &str, now: &chrono::DateTime<Utc>) {
    let _ = sqlx::query(
        "INSERT INTO login_attempts (username, attempted_at, success) VALUES (?1, ?2, 0)"
    )
    .bind(username)
    .bind(now.to_rfc3339())
    .execute(pool);
}

#[tauri::command]
pub async fn logout(
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<(), String> {
    sqlx::query("UPDATE sessions SET revoked_at = datetime('now') WHERE token = ?1 AND revoked_at IS NULL")
        .bind(&token)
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
    let session: Option<Session> = sqlx::query_as::<_, Session>(
        "SELECT id, user_id, token, created_at, expires_at, revoked_at FROM sessions WHERE token = ?1"
    )
    .bind(&token)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let session = session.ok_or_else(|| ForensatorError::Auth("Invalid session token".to_string()).to_string())?;

    if session.revoked_at.is_some() {
        return Err(ForensatorError::Auth("Session has been revoked".to_string()).to_string());
    }

    let now = Utc::now().to_rfc3339();
    if session.expires_at < now {
        return Err(ForensatorError::Auth("Session has expired".to_string()).to_string());
    }

    let user: Option<User> = sqlx::query_as::<_, User>(
        "SELECT id, username, password_hash, full_name, badge_number, agency, created_at FROM users WHERE id = ?1"
    )
    .bind(&session.user_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    user.ok_or_else(|| ForensatorError::NotFound("User not found".to_string()).to_string())
}
