use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::db::models::CustodyRecord;
use crate::error::Result;

pub async fn record_custody_action(
    pool: &SqlitePool,
    evidence_id: &str,
    action: &str,
    actor_id: &str,
    location: Option<&str>,
    notes: Option<&str>,
) -> Result<CustodyRecord> {
    let previous_hash = get_last_hash(pool, evidence_id).await?;

    let id = Uuid::new_v4().to_string();
    let timestamp = chrono::Utc::now().to_rfc3339();

    let hash_input = format!(
        "{}{}{}{}{}{}{}",
        id,
        evidence_id,
        action,
        actor_id,
        timestamp,
        previous_hash.as_deref().unwrap_or(""),
        notes.unwrap_or("")
    );

    let current_hash = compute_hash(&hash_input);

    let record = CustodyRecord {
        id: id.clone(),
        evidence_id: evidence_id.to_string(),
        action: action.to_string(),
        actor_id: actor_id.to_string(),
        timestamp: timestamp.clone(),
        location: location.map(|s| s.to_string()),
        notes: notes.map(|s| s.to_string()),
        previous_hash: previous_hash.clone(),
        current_hash: current_hash.clone(),
    };

    sqlx::query(
        "INSERT INTO custody_chain (id, evidence_id, action, actor_id, timestamp, location, notes, previous_hash, current_hash)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)"
    )
    .bind(&record.id)
    .bind(&record.evidence_id)
    .bind(&record.action)
    .bind(&record.actor_id)
    .bind(&record.timestamp)
    .bind(&record.location)
    .bind(&record.notes)
    .bind(&record.previous_hash)
    .bind(&record.current_hash)
    .execute(pool)
    .await?;

    Ok(record)
}

async fn get_last_hash(pool: &SqlitePool, evidence_id: &str) -> Result<Option<String>> {
    let result: Option<(Option<String>,)> = sqlx::query_as(
        "SELECT current_hash FROM custody_chain WHERE evidence_id = ?1 ORDER BY timestamp DESC LIMIT 1"
    )
    .bind(evidence_id)
    .fetch_optional(pool)
    .await?;

    Ok(result.and_then(|r| r.0))
}

pub async fn get_custody_chain(pool: &SqlitePool, evidence_id: &str) -> Result<Vec<CustodyRecord>> {
    let records = sqlx::query_as::<_, CustodyRecord>(
        "SELECT * FROM custody_chain WHERE evidence_id = ?1 ORDER BY timestamp ASC"
    )
    .bind(evidence_id)
    .fetch_all(pool)
    .await?;

    Ok(records)
}

pub async fn verify_chain_integrity(pool: &SqlitePool, evidence_id: &str) -> Result<bool> {
    let records = get_custody_chain(pool, evidence_id).await?;

    for (i, record) in records.iter().enumerate() {
        let expected_previous = if i == 0 {
            None
        } else {
            Some(records[i - 1].current_hash.clone())
        };

        if record.previous_hash != expected_previous {
            return Ok(false);
        }

        let hash_input = format!(
            "{}{}{}{}{}{}{}",
            record.id,
            record.evidence_id,
            record.action,
            record.actor_id,
            record.timestamp,
            record.previous_hash.as_deref().unwrap_or(""),
            record.notes.as_deref().unwrap_or("")
        );

        let expected_hash = compute_hash(&hash_input);
        if record.current_hash != expected_hash {
            return Ok(false);
        }
    }

    Ok(true)
}

fn compute_hash(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}
