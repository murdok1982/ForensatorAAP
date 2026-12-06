//! Tamper-evident chain of custody.
//!
//! This is a hash chain stored in a local database. It is *tamper-evident*: a
//! modified or deleted record is detectable when verification runs and the head
//! hash has been anchored elsewhere (for example in a signed manifest).
//!
//! It is NOT a blockchain and it is NOT tamper-resistant storage. An attacker
//! with write access to the database can rewrite the whole chain; that is why
//! signed manifests and external anchoring are required for stronger claims.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::canonical::to_canonical_bytes;
use crate::error::Result;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustodyEvent {
    pub event_id: String,
    pub case_id: String,
    pub evidence_id: Option<String>,
    pub acquisition_id: Option<String>,
    pub sequence: i64,
    pub actor_id: String,
    pub action: String,
    pub timestamp_utc: String,
    pub location: Option<String>,
    pub reason: Option<String>,
    pub previous_hash: Option<String>,
    pub current_hash: String,
    pub operation_id: String,
    pub tool_version: Option<String>,
    pub metadata: Option<Value>,
    pub signature: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CustodyEventDraft {
    pub case_id: String,
    pub evidence_id: Option<String>,
    pub acquisition_id: Option<String>,
    pub actor_id: String,
    pub action: String,
    pub timestamp_utc: String,
    pub location: Option<String>,
    pub reason: Option<String>,
    pub operation_id: String,
    pub tool_version: Option<String>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChainVerification {
    pub valid: bool,
    pub events_checked: usize,
    pub head_hash: Option<String>,
    pub errors: Vec<String>,
}

impl CustodyEvent {
    /// Fields covered by the link hash. `current_hash` and `signature` are
    /// excluded because they are the outputs of the operation.
    fn hash_payload(&self) -> Result<Vec<u8>> {
        #[derive(Serialize)]
        struct Payload<'a> {
            event_id: &'a str,
            case_id: &'a str,
            evidence_id: &'a Option<String>,
            acquisition_id: &'a Option<String>,
            sequence: i64,
            actor_id: &'a str,
            action: &'a str,
            timestamp_utc: &'a str,
            location: &'a Option<String>,
            reason: &'a Option<String>,
            previous_hash: &'a Option<String>,
            operation_id: &'a str,
            tool_version: &'a Option<String>,
            metadata: &'a Option<Value>,
        }
        to_canonical_bytes(&Payload {
            event_id: &self.event_id,
            case_id: &self.case_id,
            evidence_id: &self.evidence_id,
            acquisition_id: &self.acquisition_id,
            sequence: self.sequence,
            actor_id: &self.actor_id,
            action: &self.action,
            timestamp_utc: &self.timestamp_utc,
            location: &self.location,
            reason: &self.reason,
            previous_hash: &self.previous_hash,
            operation_id: &self.operation_id,
            tool_version: &self.tool_version,
            metadata: &self.metadata,
        })
    }

    pub fn compute_hash(&self) -> Result<String> {
        let mut hasher = Sha256::new();
        hasher.update(self.hash_payload()?);
        Ok(hex::encode(hasher.finalize()))
    }

    pub fn append(previous: Option<&CustodyEvent>, draft: CustodyEventDraft) -> Result<Self> {
        let sequence = previous.map(|event| event.sequence + 1).unwrap_or(1);
        let previous_hash = previous.map(|event| event.current_hash.clone());
        let event_id = uuid::Uuid::new_v4().to_string();

        let mut event = CustodyEvent {
            event_id,
            case_id: draft.case_id,
            evidence_id: draft.evidence_id,
            acquisition_id: draft.acquisition_id,
            sequence,
            actor_id: draft.actor_id,
            action: draft.action,
            timestamp_utc: draft.timestamp_utc,
            location: draft.location,
            reason: draft.reason,
            previous_hash,
            current_hash: String::new(),
            operation_id: draft.operation_id,
            tool_version: draft.tool_version,
            metadata: draft.metadata,
            signature: None,
        };
        event.current_hash = event.compute_hash()?;
        Ok(event)
    }
}

pub fn verify_events(events: &[CustodyEvent]) -> ChainVerification {
    let mut errors = Vec::new();
    let mut previous: Option<&CustodyEvent> = None;
    let mut seen_ids = std::collections::HashSet::new();

    if events.is_empty() {
        return ChainVerification {
            valid: false,
            events_checked: 0,
            head_hash: None,
            errors: vec!["chain is empty".to_string()],
        };
    }

    for (index, event) in events.iter().enumerate() {
        if !seen_ids.insert(event.event_id.clone()) {
            errors.push(format!("duplicate event id at index {index}"));
        }

        let expected_sequence = index as i64 + 1;
        if event.sequence != expected_sequence {
            errors.push(format!(
                "sequence gap at index {index}: expected {expected_sequence}, found {}",
                event.sequence
            ));
        }

        match previous {
            None => {
                if event.previous_hash.is_some() {
                    errors.push("first event must not have a previous hash".to_string());
                }
            }
            Some(prev) => {
                if event.previous_hash.as_deref() != Some(prev.current_hash.as_str()) {
                    errors.push(format!("broken previous_hash link at index {index}"));
                }
            }
        }

        match event.compute_hash() {
            Ok(computed) if computed != event.current_hash => {
                errors.push(format!("record content was modified at index {index}"));
            }
            Ok(_) => {}
            Err(error) => errors.push(format!("cannot recompute hash at index {index}: {error}")),
        }

        previous = Some(event);
    }

    ChainVerification {
        valid: errors.is_empty(),
        events_checked: events.len(),
        head_hash: events.last().map(|event| event.current_hash.clone()),
        errors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn draft(actor: &str, action: &str, seq: usize) -> CustodyEventDraft {
        CustodyEventDraft {
            case_id: "case-1".into(),
            evidence_id: Some("ev-1".into()),
            acquisition_id: Some("acq-1".into()),
            actor_id: actor.into(),
            action: action.into(),
            timestamp_utc: format!("2026-01-01T00:00:{:02}Z", seq),
            location: Some("Lab A".into()),
            reason: Some("test".into()),
            operation_id: format!("op-{seq}"),
            tool_version: Some("forensator-core 0.2.0".into()),
            metadata: Some(json!({"note": "value"})),
        }
    }

    fn chain() -> Vec<CustodyEvent> {
        let first = CustodyEvent::append(None, draft("user-1", "REGISTERED", 1)).unwrap();
        let second = CustodyEvent::append(Some(&first), draft("user-2", "SEALED", 2)).unwrap();
        let third = CustodyEvent::append(Some(&second), draft("user-2", "ANALYZED", 3)).unwrap();
        vec![first, second, third]
    }

    #[test]
    fn valid_chain_verifies() {
        let events = chain();
        let report = verify_events(&events);
        assert!(report.valid, "{:?}", report.errors);
        assert_eq!(report.events_checked, 3);
        assert_eq!(report.head_hash, Some(events[2].current_hash.clone()));
    }

    #[test]
    fn content_tampering_is_detected() {
        let mut events = chain();
        events[1].reason = Some("fabricated".into());
        let report = verify_events(&events);
        assert!(!report.valid);
        assert!(report.errors.iter().any(|e| e.contains("modified")));
    }

    #[test]
    fn deleting_a_record_is_detected() {
        let mut events = chain();
        events.remove(1);
        let report = verify_events(&events);
        assert!(!report.valid);
        assert!(report.errors.iter().any(|e| e.contains("sequence gap")));
    }

    #[test]
    fn reordering_is_detected() {
        let mut events = chain();
        events.swap(1, 2);
        let report = verify_events(&events);
        assert!(!report.valid);
    }

    #[test]
    fn empty_chain_is_not_valid() {
        assert!(!verify_events(&[]).valid);
    }
}
