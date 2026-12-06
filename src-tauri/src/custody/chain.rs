use forensator_core::custody::{verify_events, ChainVerification, CustodyEvent, CustodyEventDraft};
use serde_json::Value;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::db::models::{CaseAuditRow, CustodyEventRow, CustodyRecord};
use crate::error::{ForensatorError, Result};

// Serializes chain appends so two concurrent operations cannot read the same
// "last sequence" and fork the chain.
static CHAIN_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn tool_version() -> String {
    format!("forensator-aap {}", env!("CARGO_PKG_VERSION"))
}

pub async fn record_case_event(
    pool: &SqlitePool,
    case_id: &str,
    actor_id: &str,
    action: &str,
    reason: Option<&str>,
    operation_id: &str,
    metadata: Option<Value>,
) -> Result<CaseAuditRow> {
    let _guard = CHAIN_LOCK.lock().await;

    let previous: Option<(i64, String)> = sqlx::query_as(
        "SELECT sequence, current_hash FROM case_audit_events
         WHERE case_id = ?1 ORDER BY sequence DESC LIMIT 1",
    )
    .bind(case_id)
    .fetch_optional(pool)
    .await?;

    let draft = CustodyEventDraft {
        case_id: case_id.to_string(),
        evidence_id: None,
        acquisition_id: None,
        actor_id: actor_id.to_string(),
        action: action.to_string(),
        timestamp_utc: chrono::Utc::now().to_rfc3339(),
        location: None,
        reason: reason.map(|value| value.to_string()),
        operation_id: operation_id.to_string(),
        tool_version: Some(tool_version()),
        metadata,
    };

    let previous_event = previous.as_ref().map(|(sequence, hash)| CustodyEvent {
        event_id: String::new(),
        case_id: case_id.to_string(),
        evidence_id: None,
        acquisition_id: None,
        sequence: *sequence,
        actor_id: String::new(),
        action: String::new(),
        timestamp_utc: String::new(),
        location: None,
        reason: None,
        previous_hash: None,
        current_hash: hash.clone(),
        operation_id: String::new(),
        tool_version: None,
        metadata: None,
        signature: None,
    });

    let event = CustodyEvent::append(previous_event.as_ref(), draft)
        .map_err(|e| ForensatorError::Forensic(e.to_string()))?;
    let metadata_json = event
        .metadata
        .as_ref()
        .map(serde_json::to_string)
        .transpose()?;

    let row = CaseAuditRow {
        event_id: event.event_id.clone(),
        case_id: event.case_id.clone(),
        sequence: event.sequence,
        actor_id: event.actor_id.clone(),
        action: event.action.clone(),
        timestamp_utc: event.timestamp_utc.clone(),
        reason: event.reason.clone(),
        previous_hash: event.previous_hash.clone(),
        current_hash: event.current_hash.clone(),
        operation_id: event.operation_id.clone(),
        tool_version: event.tool_version.clone(),
        metadata_json,
    };

    sqlx::query(
        "INSERT INTO case_audit_events
         (event_id, case_id, sequence, actor_id, action, timestamp_utc, reason,
          previous_hash, current_hash, operation_id, tool_version, metadata_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
    )
    .bind(&row.event_id)
    .bind(&row.case_id)
    .bind(row.sequence)
    .bind(&row.actor_id)
    .bind(&row.action)
    .bind(&row.timestamp_utc)
    .bind(&row.reason)
    .bind(&row.previous_hash)
    .bind(&row.current_hash)
    .bind(&row.operation_id)
    .bind(&row.tool_version)
    .bind(&row.metadata_json)
    .execute(pool)
    .await?;

    Ok(row)
}

#[allow(clippy::too_many_arguments)]
pub async fn record_evidence_event(
    pool: &SqlitePool,
    case_id: &str,
    evidence_id: &str,
    acquisition_id: Option<&str>,
    actor_id: &str,
    action: &str,
    reason: Option<&str>,
    operation_id: &str,
    metadata: Option<Value>,
) -> Result<CustodyEventRow> {
    let _guard = CHAIN_LOCK.lock().await;

    let previous: Option<(i64, String)> = sqlx::query_as(
        "SELECT sequence, current_hash FROM custody_events
         WHERE evidence_id = ?1 ORDER BY sequence DESC LIMIT 1",
    )
    .bind(evidence_id)
    .fetch_optional(pool)
    .await?;

    let draft = CustodyEventDraft {
        case_id: case_id.to_string(),
        evidence_id: Some(evidence_id.to_string()),
        acquisition_id: acquisition_id.map(|value| value.to_string()),
        actor_id: actor_id.to_string(),
        action: action.to_string(),
        timestamp_utc: chrono::Utc::now().to_rfc3339(),
        location: None,
        reason: reason.map(|value| value.to_string()),
        operation_id: operation_id.to_string(),
        tool_version: Some(tool_version()),
        metadata,
    };

    let previous_event = previous.as_ref().map(|(sequence, hash)| CustodyEvent {
        event_id: String::new(),
        case_id: case_id.to_string(),
        evidence_id: Some(evidence_id.to_string()),
        acquisition_id: None,
        sequence: *sequence,
        actor_id: String::new(),
        action: String::new(),
        timestamp_utc: String::new(),
        location: None,
        reason: None,
        previous_hash: None,
        current_hash: hash.clone(),
        operation_id: String::new(),
        tool_version: None,
        metadata: None,
        signature: None,
    });

    let event = CustodyEvent::append(previous_event.as_ref(), draft)
        .map_err(|e| ForensatorError::Forensic(e.to_string()))?;
    let metadata_json = event
        .metadata
        .as_ref()
        .map(serde_json::to_string)
        .transpose()?;

    let row = CustodyEventRow {
        event_id: event.event_id.clone(),
        case_id: event.case_id.clone(),
        evidence_id: evidence_id.to_string(),
        acquisition_id: event.acquisition_id.clone(),
        sequence: event.sequence,
        actor_id: event.actor_id.clone(),
        action: event.action.clone(),
        timestamp_utc: event.timestamp_utc.clone(),
        location: event.location.clone(),
        reason: event.reason.clone(),
        previous_hash: event.previous_hash.clone(),
        current_hash: event.current_hash.clone(),
        operation_id: event.operation_id.clone(),
        tool_version: event.tool_version.clone(),
        metadata_json,
        signature_json: None,
    };

    sqlx::query(
        "INSERT INTO custody_events
         (event_id, case_id, evidence_id, acquisition_id, sequence, actor_id, action,
          timestamp_utc, location, reason, previous_hash, current_hash, operation_id,
          tool_version, metadata_json, signature_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
    )
    .bind(&row.event_id)
    .bind(&row.case_id)
    .bind(&row.evidence_id)
    .bind(&row.acquisition_id)
    .bind(row.sequence)
    .bind(&row.actor_id)
    .bind(&row.action)
    .bind(&row.timestamp_utc)
    .bind(&row.location)
    .bind(&row.reason)
    .bind(&row.previous_hash)
    .bind(&row.current_hash)
    .bind(&row.operation_id)
    .bind(&row.tool_version)
    .bind(&row.metadata_json)
    .bind(&row.signature_json)
    .execute(pool)
    .await?;

    Ok(row)
}

pub async fn get_event_rows(pool: &SqlitePool, evidence_id: &str) -> Result<Vec<CustodyEventRow>> {
    let rows = sqlx::query_as::<_, CustodyEventRow>(
        "SELECT event_id, case_id, evidence_id, acquisition_id, sequence, actor_id, action,
                timestamp_utc, location, reason, previous_hash, current_hash, operation_id,
                tool_version, metadata_json, signature_json
         FROM custody_events WHERE evidence_id = ?1 ORDER BY sequence ASC",
    )
    .bind(evidence_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_case_event_rows(pool: &SqlitePool, case_id: &str) -> Result<Vec<CaseAuditRow>> {
    let rows = sqlx::query_as::<_, CaseAuditRow>(
        "SELECT event_id, case_id, sequence, actor_id, action, timestamp_utc, reason,
                previous_hash, current_hash, operation_id, tool_version, metadata_json
         FROM case_audit_events WHERE case_id = ?1 ORDER BY sequence ASC",
    )
    .bind(case_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

fn row_to_event(row: &CustodyEventRow) -> CustodyEvent {
    CustodyEvent {
        event_id: row.event_id.clone(),
        case_id: row.case_id.clone(),
        evidence_id: Some(row.evidence_id.clone()),
        acquisition_id: row.acquisition_id.clone(),
        sequence: row.sequence,
        actor_id: row.actor_id.clone(),
        action: row.action.clone(),
        timestamp_utc: row.timestamp_utc.clone(),
        location: row.location.clone(),
        reason: row.reason.clone(),
        previous_hash: row.previous_hash.clone(),
        current_hash: row.current_hash.clone(),
        operation_id: row.operation_id.clone(),
        tool_version: row.tool_version.clone(),
        metadata: row
            .metadata_json
            .as_ref()
            .and_then(|value| serde_json::from_str(value).ok()),
        signature: None,
    }
}

pub async fn verify_chain_detailed(
    pool: &SqlitePool,
    evidence_id: &str,
) -> Result<ChainVerification> {
    let rows = get_event_rows(pool, evidence_id).await?;
    let events: Vec<CustodyEvent> = rows.iter().map(row_to_event).collect();
    Ok(verify_events(&events))
}

pub async fn verify_chain_integrity(pool: &SqlitePool, evidence_id: &str) -> Result<bool> {
    Ok(verify_chain_detailed(pool, evidence_id).await?.valid)
}

pub async fn verify_case_audit(pool: &SqlitePool, case_id: &str) -> Result<ChainVerification> {
    let rows = get_case_event_rows(pool, case_id).await?;
    let events: Vec<CustodyEvent> = rows
        .iter()
        .map(|row| CustodyEvent {
            event_id: row.event_id.clone(),
            case_id: row.case_id.clone(),
            evidence_id: None,
            acquisition_id: None,
            sequence: row.sequence,
            actor_id: row.actor_id.clone(),
            action: row.action.clone(),
            timestamp_utc: row.timestamp_utc.clone(),
            location: None,
            reason: row.reason.clone(),
            previous_hash: row.previous_hash.clone(),
            current_hash: row.current_hash.clone(),
            operation_id: row.operation_id.clone(),
            tool_version: row.tool_version.clone(),
            metadata: row
                .metadata_json
                .as_ref()
                .and_then(|value| serde_json::from_str(value).ok()),
            signature: None,
        })
        .collect();
    Ok(verify_events(&events))
}

pub async fn chain_head(pool: &SqlitePool, evidence_id: &str) -> Result<Option<String>> {
    let head: Option<(String,)> = sqlx::query_as(
        "SELECT current_hash FROM custody_events
         WHERE evidence_id = ?1 ORDER BY sequence DESC LIMIT 1",
    )
    .bind(evidence_id)
    .fetch_optional(pool)
    .await?;
    Ok(head.map(|(hash,)| hash))
}

/// Legacy-shaped view for the existing UI contract.
pub async fn get_custody_chain(pool: &SqlitePool, evidence_id: &str) -> Result<Vec<CustodyRecord>> {
    let rows = get_event_rows(pool, evidence_id).await?;
    Ok(rows
        .into_iter()
        .map(|row| CustodyRecord {
            id: row.event_id,
            evidence_id: row.evidence_id,
            action: row.action,
            actor_id: row.actor_id,
            timestamp: row.timestamp_utc,
            location: row.location,
            notes: row.reason,
            previous_hash: row.previous_hash,
            current_hash: row.current_hash,
        })
        .collect())
}

pub fn new_operation_id() -> String {
    Uuid::new_v4().to_string()
}
