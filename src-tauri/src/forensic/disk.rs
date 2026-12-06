//! Deprecated compatibility shim.
//!
//! The original implementation of this module labelled `dc3dd` output as E01
//! and "verified" an image by recomputing the destination hash and comparing it
//! with itself. Both defects are removed. Real acquisitions are implemented in
//! [`crate::acquisition`], where the format adapter is explicit and the
//! verification compares independent values.

pub use crate::acquisition::platform::{check_system_disk, source_size};

/// Kept for callers that only need the boolean answer. Prefer
/// [`check_system_disk`] to get the reasoning and certainty flag.
pub fn is_system_drive(device_path: &str) -> bool {
    check_system_disk(std::path::Path::new(device_path)).is_system_disk
}
