//! Explicit evidence lifecycle.
//!
//! Only the transitions declared here are accepted. Every transition carried by
//! the application must additionally be persisted with actor, reason, UTC
//! timestamp, previous state, new state, evidence id and operation id.

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EvidenceState {
    Received,
    Registered,
    Acquiring,
    Acquired,
    Sealed,
    WorkingCopyCreated,
    Analyzing,
    Analyzed,
    Exported,
    Archived,
    Quarantined,
}

impl EvidenceState {
    pub fn as_str(&self) -> &'static str {
        match self {
            EvidenceState::Received => "RECEIVED",
            EvidenceState::Registered => "REGISTERED",
            EvidenceState::Acquiring => "ACQUIRING",
            EvidenceState::Acquired => "ACQUIRED",
            EvidenceState::Sealed => "SEALED",
            EvidenceState::WorkingCopyCreated => "WORKING_COPY_CREATED",
            EvidenceState::Analyzing => "ANALYZING",
            EvidenceState::Analyzed => "ANALYZED",
            EvidenceState::Exported => "EXPORTED",
            EvidenceState::Archived => "ARCHIVED",
            EvidenceState::Quarantined => "QUARANTINED",
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "RECEIVED" => Ok(EvidenceState::Received),
            "REGISTERED" => Ok(EvidenceState::Registered),
            "ACQUIRING" => Ok(EvidenceState::Acquiring),
            "ACQUIRED" => Ok(EvidenceState::Acquired),
            "SEALED" => Ok(EvidenceState::Sealed),
            "WORKING_COPY_CREATED" => Ok(EvidenceState::WorkingCopyCreated),
            "ANALYZING" => Ok(EvidenceState::Analyzing),
            "ANALYZED" => Ok(EvidenceState::Analyzed),
            "EXPORTED" => Ok(EvidenceState::Exported),
            "ARCHIVED" => Ok(EvidenceState::Archived),
            "QUARANTINED" => Ok(EvidenceState::Quarantined),
            other => Err(CoreError::Validation(format!(
                "unknown evidence state: {other}"
            ))),
        }
    }

    /// Terminal states still allow archival/quarantine.
    pub fn allowed_next(&self) -> &'static [EvidenceState] {
        use EvidenceState::*;
        match self {
            Received => &[Registered, Quarantined, Archived],
            Registered => &[Acquiring, Sealed, Quarantined, Archived],
            Acquiring => &[Acquired, Registered, Quarantined],
            Acquired => &[Sealed, WorkingCopyCreated, Quarantined],
            Sealed => &[WorkingCopyCreated, Exported, Archived, Quarantined],
            WorkingCopyCreated => &[Analyzing, Archived, Quarantined],
            Analyzing => &[Analyzed, Quarantined],
            Analyzed => &[Exported, WorkingCopyCreated, Archived, Quarantined],
            Exported => &[Archived, WorkingCopyCreated, Quarantined],
            Archived => &[Quarantined],
            Quarantined => &[Archived],
        }
    }

    pub fn can_transition_to(&self, next: EvidenceState) -> bool {
        self.allowed_next().contains(&next)
    }

    pub fn require_transition(&self, next: EvidenceState) -> Result<()> {
        if self.can_transition_to(next) {
            Ok(())
        } else {
            Err(CoreError::InvalidTransition(
                self.as_str().to_string(),
                next.as_str().to_string(),
            ))
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transition {
    pub evidence_id: String,
    pub case_id: String,
    pub actor_id: String,
    pub operation_id: String,
    pub reason: String,
    pub from: EvidenceState,
    pub to: EvidenceState,
    pub timestamp_utc: String,
    pub result: String,
}

impl Transition {
    pub fn validate(&self) -> Result<()> {
        if self.reason.trim().is_empty() {
            return Err(CoreError::Validation(
                "a lifecycle transition requires a non-empty reason".to_string(),
            ));
        }
        if self.operation_id.trim().is_empty() {
            return Err(CoreError::Validation(
                "a lifecycle transition requires an operation id".to_string(),
            ));
        }
        self.from.require_transition(self.to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path_is_accepted() {
        assert!(EvidenceState::Received.can_transition_to(EvidenceState::Registered));
        assert!(EvidenceState::Registered.can_transition_to(EvidenceState::Acquiring));
        assert!(EvidenceState::Acquiring.can_transition_to(EvidenceState::Acquired));
        assert!(EvidenceState::Acquired.can_transition_to(EvidenceState::Sealed));
    }

    #[test]
    fn arbitrary_jumps_are_rejected() {
        assert!(!EvidenceState::Received.can_transition_to(EvidenceState::Analyzed));
        assert!(EvidenceState::Received
            .require_transition(EvidenceState::Analyzed)
            .is_err());
    }

    #[test]
    fn transition_requires_reason_and_operation() {
        let mut transition = Transition {
            evidence_id: "ev-1".into(),
            case_id: "case-1".into(),
            actor_id: "user-1".into(),
            operation_id: "op-1".into(),
            reason: "acquisition complete".into(),
            from: EvidenceState::Acquiring,
            to: EvidenceState::Acquired,
            timestamp_utc: "2026-01-01T00:00:00Z".into(),
            result: "ok".into(),
        };
        assert!(transition.validate().is_ok());
        transition.reason = "   ".into();
        assert!(transition.validate().is_err());
    }
}
