//! Ed25519 signatures for manifests and reports.
//!
//! Private keys are 32-byte seeds stored outside the repository and outside the
//! database, in a file that must be owner-readable only (mode 0600 on Unix).
//! This module refuses to load a key file that is group/world accessible.
//! OS keychain integration is deliberately not claimed here: it is tracked as
//! future work in the threat model.

use std::io::Write;
use std::path::Path;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, Result};

pub const ALGORITHM: &str = "Ed25519";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignatureBlock {
    pub algorithm: String,
    pub public_key_hex: String,
    pub signature_hex: String,
    pub signed_at_utc: String,
    pub signer_identity: String,
}

pub struct KeyPair {
    signing: SigningKey,
}

impl KeyPair {
    pub fn generate() -> Self {
        let mut seed = [0u8; 32];
        OsRng.fill_bytes(&mut seed);
        Self {
            signing: SigningKey::from_bytes(&seed),
        }
    }

    pub fn from_seed_hex(seed_hex: &str) -> Result<Self> {
        let bytes = hex::decode(seed_hex)
            .map_err(|error| CoreError::Signature(format!("invalid seed hex: {error}")))?;
        let seed: [u8; 32] = bytes
            .try_into()
            .map_err(|_| CoreError::Signature("Ed25519 seed must be 32 bytes".to_string()))?;
        Ok(Self {
            signing: SigningKey::from_bytes(&seed),
        })
    }

    pub fn seed_hex(&self) -> String {
        hex::encode(self.signing.to_bytes())
    }

    pub fn public_key_hex(&self) -> String {
        hex::encode(self.verifying_key().to_bytes())
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        self.signing.verifying_key()
    }

    pub fn sign(
        &self,
        message: &[u8],
        signer_identity: &str,
        timestamp_utc: &str,
    ) -> SignatureBlock {
        let signature = self.signing.sign(message);
        SignatureBlock {
            algorithm: ALGORITHM.to_string(),
            public_key_hex: self.public_key_hex(),
            signature_hex: hex::encode(signature.to_bytes()),
            signed_at_utc: timestamp_utc.to_string(),
            signer_identity: signer_identity.to_string(),
        }
    }

    /// Persists the private key seed with owner-only permissions. Existing files
    /// are never overwritten.
    pub fn save_private_key(&self, path: &Path) -> Result<()> {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(path).map_err(|error| {
            CoreError::Signature(format!(
                "cannot create private key file {}: {error}",
                path.display()
            ))
        })?;
        file.write_all(self.seed_hex().as_bytes())?;
        file.sync_all()?;
        Ok(())
    }

    pub fn load_private_key(path: &Path) -> Result<Self> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let metadata = std::fs::metadata(path)?;
            if metadata.permissions().mode() & 0o077 != 0 {
                return Err(CoreError::Signature(format!(
                    "{}: private key permissions are too open (require 0600)",
                    path.display()
                )));
            }
        }
        let seed = std::fs::read_to_string(path)?;
        Self::from_seed_hex(seed.trim())
    }
}

pub fn verify(public_key_hex: &str, message: &[u8], signature_hex: &str) -> Result<bool> {
    let public_bytes = hex::decode(public_key_hex)
        .map_err(|error| CoreError::Signature(format!("invalid public key hex: {error}")))?;
    let public_array: [u8; 32] = public_bytes
        .try_into()
        .map_err(|_| CoreError::Signature("Ed25519 public key must be 32 bytes".to_string()))?;
    let verifying = VerifyingKey::from_bytes(&public_array)
        .map_err(|error| CoreError::Signature(format!("invalid public key: {error}")))?;

    let signature_bytes = hex::decode(signature_hex)
        .map_err(|error| CoreError::Signature(format!("invalid signature hex: {error}")))?;
    let signature_array: [u8; 64] = signature_bytes
        .try_into()
        .map_err(|_| CoreError::Signature("Ed25519 signature must be 64 bytes".to_string()))?;
    let signature = Signature::from_bytes(&signature_array);

    match verifying.verify_strict(message, &signature) {
        Ok(()) => Ok(true),
        Err(_) => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_and_verify_round_trip() {
        let keys = KeyPair::generate();
        let block = keys.sign(b"manifest", "examiner@lab", "2026-01-01T00:00:00Z");
        assert_eq!(block.algorithm, ALGORITHM);
        assert!(verify(&block.public_key_hex, b"manifest", &block.signature_hex).unwrap());
        assert!(!verify(&block.public_key_hex, b"tampered", &block.signature_hex).unwrap());
    }

    #[test]
    fn corrupted_signature_is_rejected() {
        let keys = KeyPair::generate();
        let block = keys.sign(b"manifest", "examiner@lab", "2026-01-01T00:00:00Z");
        let mut bytes = hex::decode(&block.signature_hex).unwrap();
        bytes[0] ^= 0xFF;
        let corrupted = hex::encode(bytes);
        assert!(!verify(&block.public_key_hex, b"manifest", &corrupted).unwrap());
    }

    #[test]
    fn seed_round_trip_produces_same_public_key() {
        let keys = KeyPair::generate();
        let restored = KeyPair::from_seed_hex(&keys.seed_hex()).unwrap();
        assert_eq!(keys.public_key_hex(), restored.public_key_hex());
    }

    #[cfg(unix)]
    #[test]
    fn private_keys_are_owner_only_and_not_overwritten() {
        use std::os::unix::fs::PermissionsExt;
        let keys = KeyPair::generate();
        let path = std::env::temp_dir().join(format!("forensator-key-{}", uuid::Uuid::new_v4()));
        keys.save_private_key(&path).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert!(keys.save_private_key(&path).is_err());

        let loaded = KeyPair::load_private_key(&path).unwrap();
        assert_eq!(keys.public_key_hex(), loaded.public_key_hex());

        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(KeyPair::load_private_key(&path).is_err());
        let _ = std::fs::remove_file(&path);
    }
}
