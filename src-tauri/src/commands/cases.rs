use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::{Case, NewCase};
use crate::error::ForensatorError;
use crate::security;

#[tauri::command]
pub async fn list_cases(
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<Case>, String> {
    security::validate_session(&*pool, &token).await?;

    let cases = sqlx::query_as::<_, Case>("SELECT * FROM cases ORDER BY created_at DESC")
        .fetch_all(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(cases)
}

#[tauri::command]
pub async fn get_case(
    case_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Case, String> {
    security::validate_session(&*pool, &token).await?;

    let case: Option<Case> = sqlx::query_as::<_, Case>("SELECT * FROM cases WHERE id = ?1")
        .bind(&case_id)
        .fetch_optional(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    case.ok_or_else(|| ForensatorError::NotFound("Case not found".to_string()).to_string())
}

#[tauri::command]
pub async fn create_case(
    data: NewCase,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Case, String> {
    let session = security::validate_session(&*pool, &token).await?;

    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let priority = data.priority.unwrap_or_else(|| "medium".to_string());

    let case = Case {
        id: id.clone(),
        case_number: data.case_number.clone(),
        title: data.title.clone(),
        description: data.description.clone(),
        examiner_id: session.user_id.clone(),
        status: "open".to_string(),
        priority: Some(priority.clone()),
        created_at: now.clone(),
        updated_at: now.clone(),
        closed_at: None,
    };

    sqlx::query(
        "INSERT INTO cases (id, case_number, title, description, examiner_id, status, priority, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)"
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
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_custody_action(
        &*pool,
        &id,
        "case_created",
        &session.user_id,
        None,
        Some(&format!("Case created: {} - {}", case.case_number, case.title)),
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
    let session = security::validate_session(&*pool, &token).await?;

    let allowed_statuses = ["open", "in_progress", "closed"];
    if !allowed_statuses.contains(&status.as_str()) {
        return Err(ForensatorError::Validation(format!("Invalid status: {}", status)).to_string());
    }

    let now = chrono::Utc::now().to_rfc3339();

    let closed_at = if status == "closed" {
        Some(now.clone())
    } else {
        None
    };

    sqlx::query(
        "UPDATE cases SET status = ?1, updated_at = ?2, closed_at = ?3 WHERE id = ?4"
    )
    .bind(&status)
    .bind(&now)
    .bind(&closed_at)
    .bind(&case_id)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    chain::record_custody_action(
        &*pool,
        &case_id,
        "case_status_changed",
        &session.user_id,
        None,
        Some(&format!("Case status changed to: {}", status)),
    )
    .await
    .map_err(|e| e.to_string())?;

    get_case(case_id, token, pool).await
}

#[tauri::command]
pub async fn delete_case(
    case_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<(), String> {
    let session = security::validate_session(&*pool, &token).await?;

    let case: Option<Case> = sqlx::query_as::<_, Case>("SELECT * FROM cases WHERE id = ?1")
        .bind(&case_id)
        .fetch_optional(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    let case = case.ok_or_else(|| ForensatorError::NotFound("Case not found".to_string()).to_string())?;

    if case.examiner_id != session.user_id {
        return Err(ForensatorError::Auth("No tiene permisos para eliminar este caso".to_string()).to_string());
    }

    chain::record_custody_action(
        &*pool,
        &case_id,
        "case_deleted",
        &session.user_id,
        None,
        Some(&format!("Case deleted: {} - {}", case.case_number, case.title)),
    )
    .await
    .map_err(|e| e.to_string())?;

    sqlx::query("DELETE FROM cases WHERE id = ?1")
        .bind(&case_id)
        .execute(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(())
}
