//! Acquisition manifest.
//!
//! The manifest is the canonical, machine-verifiable record of an acquisition.
//! It is serialized deterministically, hashed, and can be signed with Ed25519.
//! A manifest never claims `VERIFIED` without an independent comparison:
//! either a source digest that matches the destination stream, or a successful
//! verification performed by the container tool itself.

use serde::{Deserialize, Serialize};

use crate::canonical::to_canonical_bytes;
use crate::error::Result;
use crate::hash::Digests;
use crate::signing::{verify, SignatureBlock};

pub const MANIFEST_VERSION: &str = "1.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationStatus {
    Verified,
    Unverified,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceMetadata {
    pub description: String,
    pub device_model: Option<String>,
    pub device_serial: Option<String>,
    pub size_bytes: Option<u64>,
    pub opened_read_only: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DestinationMetadata {
    pub path: String,
    pub size_bytes: u64,
    pub container_format: String,
    pub overwritten_existing: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolMetadata {
    pub name: String,
    pub version: String,
    pub binary_sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcquisitionManifest {
    pub manifest_version: String,
    pub evidence_id: String,
    pub case_id: String,
    pub acquisition_id: String,
    pub source: SourceMetadata,
    pub destination: DestinationMetadata,
    pub tool: ToolMetadata,
    pub operator_id: String,
    pub timestamp_utc: String,
    pub source_hash: Option<Digests>,
    pub destination_hash: Digests,
    pub verification_status: VerificationStatus,
    pub verification_method: String,
    pub acquisition_method: String,
    pub known_limitations: Vec<String>,
    pub custody_head_hash: Option<String>,
    pub notes: Option<String>,
    pub signature: Option<SignatureBlock>,
}

impl AcquisitionManifest {
    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        to_canonical_bytes(self)
    }

    /// Bytes covered by the Ed25519 signature. The signature field itself is
    /// excluded, otherwise verification could never succeed.
    pub fn signing_bytes(&self) -> Result<Vec<u8>> {
        let mut unsigned = self.clone();
        unsigned.signature = None;
        to_canonical_bytes(&unsigned)
    }

    pub fn sign(
        &mut self,
        keys: &crate::signing::KeyPair,
        signer_identity: &str,
        timestamp_utc: &str,
    ) -> Result<()> {
        let payload = self.signing_bytes()?;
        self.signature = Some(keys.sign(&payload, signer_identity, timestamp_utc));
        Ok(())
    }

    pub fn manifest_hash(&self) -> Result<String> {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(self.canonical_bytes()?);
        Ok(hex::encode(hasher.finalize()))
    }

    /// Classification rules:
    /// * `Failed` when the container tool explicitly failed verification or
    ///   both digests exist and differ.
    /// * `Verified` only when the destination stream digest matches the source
    ///   digest, or the container tool verified the image successfully.
    /// * `Unverified` otherwise; limitations are appended automatically.
    pub fn classify(
        source_hash: Option<&Digests>,
        destination_hash: &Digests,
        tool_verification: Option<bool>,
        limitations: &mut Vec<String>,
    ) -> VerificationStatus {
        if tool_verification == Some(false) {
            limitations.push("the container verification tool reported a failure".to_string());
            return VerificationStatus::Failed;
        }

        if let Some(source) = source_hash {
            if !source.sha256.eq_ignore_ascii_case(&destination_hash.sha256) {
                limitations.push("source and destination SHA-256 values do not match".to_string());
                return VerificationStatus::Failed;
            }
            return VerificationStatus::Verified;
        }

        if tool_verification == Some(true) {
            return VerificationStatus::Verified;
        }

        limitations.push(
            "no independent source digest or container verification was available; result is UNVERIFIED"
                .to_string(),
        );
        VerificationStatus::Unverified
    }

    pub fn verify_signature(&self) -> Result<bool> {
        match &self.signature {
            Some(signature) => {
                let payload = self.signing_bytes()?;
                verify(
                    &signature.public_key_hex,
                    &payload,
                    &signature.signature_hex,
                )
            }
            None => Ok(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hash::hash_bytes;

    fn dest() -> Digests {
        hash_bytes(b"evidence stream")
    }

    fn base_manifest(
        source_hash: Option<Digests>,
        status: VerificationStatus,
    ) -> AcquisitionManifest {
        AcquisitionManifest {
            manifest_version: MANIFEST_VERSION.to_string(),
            evidence_id: "ev-1".into(),
            case_id: "case-1".into(),
            acquisition_id: "acq-1".into(),
            source: SourceMetadata {
                description: "/dev/sdz".into(),
                device_model: Some("TestDisk".into()),
                device_serial: None,
                size_bytes: Some(17),
                opened_read_only: true,
            },
            destination: DestinationMetadata {
                path: "/evidence/ev-1.raw".into(),
                size_bytes: 17,
                container_format: "raw".into(),
                overwritten_existing: false,
            },
            tool: ToolMetadata {
                name: "builtin-stream-copy".into(),
                version: "0.2.0".into(),
                binary_sha256: None,
            },
            operator_id: "user-1".into(),
            timestamp_utc: "2026-01-01T00:00:00Z".into(),
            source_hash,
            destination_hash: dest(),
            verification_status: status,
            verification_method: "sha256 stream comparison".into(),
            acquisition_method: "raw".into(),
            known_limitations: vec![],
            custody_head_hash: None,
            notes: None,
            signature: None,
        }
    }

    #[test]
    fn matching_source_is_verified() {
        let mut limitations = Vec::new();
        let status = AcquisitionManifest::classify(Some(&dest()), &dest(), None, &mut limitations);
        assert_eq!(status, VerificationStatus::Verified);
        assert!(limitations.is_empty());
    }

    #[test]
    fn missing_source_is_unverified() {
        let mut limitations = Vec::new();
        let status = AcquisitionManifest::classify(None, &dest(), None, &mut limitations);
        assert_eq!(status, VerificationStatus::Unverified);
        assert!(!limitations.is_empty());
    }

    #[test]
    fn mismatch_is_failure() {
        let mut limitations = Vec::new();
        let other = hash_bytes(b"different");
        let status = AcquisitionManifest::classify(Some(&other), &dest(), None, &mut limitations);
        assert_eq!(status, VerificationStatus::Failed);
    }

    #[test]
    fn container_verification_requires_tool_success() {
        let mut limitations = Vec::new();
        assert_eq!(
            AcquisitionManifest::classify(None, &dest(), Some(true), &mut limitations),
            VerificationStatus::Verified
        );
        assert_eq!(
            AcquisitionManifest::classify(None, &dest(), Some(false), &mut limitations),
            VerificationStatus::Failed
        );
    }

    #[test]
    fn manifest_hash_is_deterministic() {
        let first = base_manifest(Some(dest()), VerificationStatus::Verified);
        let second = base_manifest(Some(dest()), VerificationStatus::Verified);
        assert_eq!(
            first.manifest_hash().unwrap(),
            second.manifest_hash().unwrap()
        );
    }

    #[test]
    fn modifying_manifest_changes_hash() {
        let manifest = base_manifest(Some(dest()), VerificationStatus::Verified);
        let mut modified = manifest.clone();
        modified.operator_id = "attacker".into();
        assert_ne!(
            manifest.manifest_hash().unwrap(),
            modified.manifest_hash().unwrap()
        );
    }

    #[test]
    fn signed_manifest_verifies_and_detects_tampering() {
        use crate::signing::KeyPair;

        let keys = KeyPair::generate();
        let mut manifest = base_manifest(Some(dest()), VerificationStatus::Verified);
        assert!(!manifest.verify_signature().unwrap());

        manifest
            .sign(&keys, "examiner@lab", "2026-01-01T00:00:00Z")
            .unwrap();
        assert!(manifest.verify_signature().unwrap());

        manifest.operator_id = "attacker".into();
        assert!(!manifest.verify_signature().unwrap());
    }
}
