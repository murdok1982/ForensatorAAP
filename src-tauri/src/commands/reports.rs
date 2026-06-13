use sqlx::SqlitePool;
use uuid::Uuid;

use crate::custody::chain;
use crate::db::models::{Analysis, CustodyRecord, Evidence, Report};
use crate::error::ForensatorError;
use crate::forensic::hash;
use crate::reports;
use crate::security;

#[tauri::command]
pub async fn generate_report(
    case_id: String,
    report_type: String,
    output_dir: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Report, String> {
    let session = security::validate_session(&*pool, &token).await?;

    security::validate_evidence_path(&output_dir)?;

    let allowed_types = ["technical", "executive"];
    if !allowed_types.contains(&report_type.as_str()) {
        return Err(ForensatorError::Validation(format!("Invalid report type: {}", report_type)).to_string());
    }
    let case = sqlx::query_as::<_, crate::db::models::Case>(
        "SELECT * FROM cases WHERE id = ?1"
    )
    .bind(&case_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?
    .ok_or_else(|| ForensatorError::NotFound("Case not found".to_string()).to_string())?;

    let examiner = sqlx::query_as::<_, crate::db::models::User>(
        "SELECT id, username, password_hash, full_name, badge_number, agency, created_at FROM users WHERE id = ?1"
    )
    .bind(&case.examiner_id)
    .fetch_optional(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?
    .ok_or_else(|| ForensatorError::NotFound("Examiner not found".to_string()).to_string())?;

    let evidences = sqlx::query_as::<_, Evidence>(
        "SELECT * FROM evidences WHERE case_id = ?1 ORDER BY acquired_at ASC"
    )
    .bind(&case_id)
    .fetch_all(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    let mut all_custody_records = Vec::new();
    for ev in &evidences {
        let records = chain::get_custody_chain(&*pool, &ev.id)
            .await
            .map_err(|e| e.to_string())?;
        all_custody_records.extend(records);
    }

    let mut all_analyses = Vec::new();
    for ev in &evidences {
        let analyses = sqlx::query_as::<_, Analysis>(
            "SELECT * FROM analyses WHERE evidence_id = ?1 ORDER BY started_at ASC"
        )
        .bind(&ev.id)
        .fetch_all(&*pool)
        .await
        .map_err(|e| ForensatorError::Database(e).to_string())?;
        all_analyses.extend(analyses);
    }

    let report_id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    let evidences_json: Vec<serde_json::Value> = evidences
        .iter()
        .map(|e| {
            serde_json::json!({
                "item_number": e.item_number,
                "description": e.description,
                "source_type": e.source_type,
                "acquisition_method": e.acquisition_method,
                "sha256_hash": e.sha256_hash,
                "md5_hash": e.md5_hash,
                "size_bytes": e.size_bytes,
                "acquired_at": e.acquired_at,
            })
        })
        .collect();

    let custody_json: Vec<serde_json::Value> = all_custody_records
        .iter()
        .map(|r| {
            serde_json::json!({
                "action": r.action,
                "timestamp": r.timestamp,
                "actor_id": r.actor_id,
                "location": r.location,
                "notes": r.notes,
                "current_hash": r.current_hash,
            })
        })
        .collect();

    let analyses_json: Vec<serde_json::Value> = all_analyses
        .iter()
        .map(|a| {
            let findings: Option<serde_json::Value> = a.findings_json.as_ref().and_then(|f| serde_json::from_str(f).ok());
            serde_json::json!({
                "module": a.module,
                "status": a.status,
                "started_at": a.started_at,
                "completed_at": a.completed_at,
                "report_excerpt": a.report_excerpt,
                "findings": findings,
            })
        })
        .collect();

    let template_data = serde_json::json!({
        "case_number": case.case_number,
        "title": case.title,
        "examiner_name": examiner.full_name.as_deref().unwrap_or(&examiner.username),
        "agency": examiner.agency.as_deref().unwrap_or("N/A"),
        "created_at": case.created_at,
        "report_date": now,
        "status": case.status,
        "priority": case.priority.as_deref().unwrap_or("medium"),
        "executive_summary": format!(
            "Investigación forense digital para el caso {}. Se analizaron {} evidencia(s) con {} análisis realizado(s).",
            case.case_number,
            evidences.len(),
            all_analyses.len()
        ),
        "evidences": evidences_json,
        "custody_records": custody_json,
        "analyses": analyses_json,
        "conclusions": "Análisis forense completado. Los hallazgos detallados se presentan en las secciones correspondientes.",
        "report_hash": "PENDING",
    });

    tokio::fs::create_dir_all(&output_dir).await
        .map_err(|e| ForensatorError::Report(format!("Failed to create output dir: {}", e)).to_string())?;

    let html_path = format!("{}/report_{}_{}.html", output_dir, case.case_number, report_id);
    let html_result = reports::html::generate_html_report(&template_data, &report_type, &html_path)
        .await
        .map_err(|e| e.to_string())?;

    let pdf_path = format!("{}/report_{}_{}.pdf", output_dir, case.case_number, report_id);
    let pdf_result = reports::pdf::generate_pdf_report(&template_data, &pdf_path)
        .await
        .map_err(|e| e.to_string())?;

    let html_hash = hash::compute_file_sha256(std::path::Path::new(&html_path))
        .await
        .map_err(|e| e.to_string())?;

    let content = serde_json::json!({
        "case": case,
        "examiner": examiner,
        "evidences": evidences_json,
        "custody_records": custody_json,
        "analyses": analyses_json,
        "report_hash": html_hash,
    });

    let report = Report {
        id: report_id.clone(),
        case_id: case_id.clone(),
        report_type: report_type.clone(),
        title: format!("Informe {} - {}", if report_type == "technical" { "Técnico" } else { "Ejecutivo" }, case.title),
        content_json: Some(content.to_string()),
        pdf_path: Some(pdf_result),
        html_path: Some(html_result),
        generated_at: now.clone(),
        generated_by: session.user_id.clone(),
    };

    sqlx::query(
        "INSERT INTO reports (id, case_id, report_type, title, content_json, pdf_path, html_path, generated_at, generated_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)"
    )
    .bind(&report.id)
    .bind(&report.case_id)
    .bind(&report.report_type)
    .bind(&report.title)
    .bind(&report.content_json)
    .bind(&report.pdf_path)
    .bind(&report.html_path)
    .bind(&report.generated_at)
    .bind(&report.generated_by)
    .execute(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(report)
}

#[tauri::command]
pub async fn list_reports(
    case_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<Report>, String> {
    security::validate_session(&*pool, &token).await?;

    let reports = sqlx::query_as::<_, Report>(
        "SELECT * FROM reports WHERE case_id = ?1 ORDER BY generated_at DESC"
    )
    .bind(&case_id)
    .fetch_all(&*pool)
    .await
    .map_err(|e| ForensatorError::Database(e).to_string())?;

    Ok(reports)
}

#[tauri::command]
pub async fn get_custody_chain(
    evidence_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<Vec<CustodyRecord>, String> {
    security::validate_session(&*pool, &token).await?;

    chain::get_custody_chain(&*pool, &evidence_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn verify_custody_integrity(
    evidence_id: String,
    token: String,
    pool: tauri::State<'_, SqlitePool>,
) -> std::result::Result<bool, String> {
    security::validate_session(&*pool, &token).await?;

    chain::verify_chain_integrity(&*pool, &evidence_id)
        .await
        .map_err(|e| e.to_string())
}
