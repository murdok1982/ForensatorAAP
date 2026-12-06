//! ForensatorAAP integrity core.
//!
//! This crate contains the forensic logic that must be unit-testable without a
//! GUI toolchain: hashing, canonical serialization, evidence lifecycle, chain
//! of custody, RBAC, path policy, process execution, acquisition manifests and
//! Ed25519 signatures.
//!
//! Design rules enforced here:
//! * Original evidence is never modified by these primitives.
//! * Every digest is computed over bytes actually read from a source or a
//!   destination; no "expected" value is derived from the value being checked.
//! * Serialization used for hashing and signing is deterministic.
//! * A verification that could not be performed is reported as unverified, not
//!   as success.

pub mod canonical;
pub mod custody;
pub mod error;
pub mod hash;
pub mod lifecycle;
pub mod manifest;
pub mod path;
pub mod process;
pub mod rbac;
pub mod signing;

pub use error::{CoreError, Result};
