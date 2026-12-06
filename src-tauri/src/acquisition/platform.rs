//! Platform specific device inspection used by the acquisition engine.

use std::path::{Path, PathBuf};

use crate::error::{ForensatorError, Result};

/// Returns the size in bytes when it can be determined safely. For regular
/// files the metadata size is used. For block devices on Linux the kernel
/// exposes the size in 512-byte sectors under /sys/class/block.
pub fn source_size(path: &Path) -> Option<u64> {
    if let Ok(metadata) = std::fs::metadata(path) {
        if metadata.is_file() {
            return Some(metadata.len());
        }
    }

    #[cfg(target_os = "linux")]
    {
        let name = path.file_name()?.to_string_lossy().to_string();
        let sys_path = PathBuf::from("/sys/class/block").join(&name).join("size");
        if let Ok(value) = std::fs::read_to_string(sys_path) {
            if let Ok(sectors) = value.trim().parse::<u64>() {
                return Some(sectors.saturating_mul(512));
            }
        }
    }

    None
}

#[derive(Debug, Clone)]
pub struct SystemDiskCheck {
    pub is_system_disk: bool,
    pub detail: String,
    pub certain: bool,
}

/// Determines whether `source` is the disk that hosts the running operating
/// system. This is intentionally dynamic: it never relies on names such as
/// /dev/sda or PhysicalDrive0.
pub fn check_system_disk(source: &Path) -> SystemDiskCheck {
    #[cfg(target_os = "linux")]
    {
        check_system_disk_linux(source)
    }

    #[cfg(not(target_os = "linux"))]
    {
        SystemDiskCheck {
            is_system_disk: false,
            detail: format!(
                "system disk detection is not implemented on this platform for {}",
                source.display()
            ),
            certain: false,
        }
    }
}

#[cfg(target_os = "linux")]
fn check_system_disk_linux(source: &Path) -> SystemDiskCheck {
    use std::os::unix::fs::MetadataExt;

    let source_canonical = match std::fs::canonicalize(source) {
        Ok(value) => value,
        Err(error) => {
            return SystemDiskCheck {
                is_system_disk: false,
                detail: format!("cannot canonicalize source: {error}"),
                certain: false,
            }
        }
    };

    let source_metadata = match std::fs::metadata(&source_canonical) {
        Ok(value) => value,
        Err(error) => {
            return SystemDiskCheck {
                is_system_disk: false,
                detail: format!("cannot stat source: {error}"),
                certain: false,
            }
        }
    };

    // Regular files (forensic images) are never the live system disk.
    if source_metadata.is_file() {
        return SystemDiskCheck {
            is_system_disk: false,
            detail: "source is a regular file".to_string(),
            certain: true,
        };
    }

    let root_major_minor = match root_device_major_minor() {
        Some(value) => value,
        None => {
            return SystemDiskCheck {
                is_system_disk: false,
                detail: "cannot determine the root filesystem device from /proc/self/mountinfo"
                    .to_string(),
                certain: false,
            }
        }
    };

    let (root_major, root_minor) = root_major_minor;
    let source_major = (source_metadata.rdev() >> 8) & 0xfff;
    let source_minor = (source_metadata.rdev() & 0xff) | ((source_metadata.rdev() >> 12) & 0xfff00);

    if source_major == root_major && source_minor == root_minor {
        return SystemDiskCheck {
            is_system_disk: true,
            detail: format!(
                "{} is the device hosting the running root filesystem",
                source_canonical.display()
            ),
            certain: true,
        };
    }

    let root_name = sysfs_name_for(root_major, root_minor);
    let source_name = source_canonical
        .file_name()
        .map(|value| value.to_string_lossy().to_string());

    if let (Some(root_name), Some(source_name)) = (root_name, source_name) {
        let root_parent = sysfs_parent(&root_name);
        if source_name == root_name
            || root_parent.as_deref() == Some(source_name.as_str())
            || (sysfs_parent(&source_name).as_deref() == Some(root_name.as_str()))
        {
            return SystemDiskCheck {
                is_system_disk: true,
                detail: format!(
                    "{} contains the root filesystem device {}",
                    source_canonical.display(),
                    root_name
                ),
                certain: true,
            };
        }
    }

    SystemDiskCheck {
        is_system_disk: false,
        detail: "source is not the root device".to_string(),
        certain: true,
    }
}

#[cfg(target_os = "linux")]
fn root_device_major_minor() -> Option<(u64, u64)> {
    let content = std::fs::read_to_string("/proc/self/mountinfo").ok()?;
    for line in content.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 5 {
            continue;
        }
        if fields[4] == "/" {
            let mut parts = fields[2].split(':');
            let major = parts.next()?.parse().ok()?;
            let minor = parts.next()?.parse().ok()?;
            return Some((major, minor));
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn sysfs_name_for(major: u64, minor: u64) -> Option<String> {
    let link = PathBuf::from(format!("/sys/dev/block/{major}:{minor}"));
    let canonical = std::fs::canonicalize(link).ok()?;
    canonical
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
}

#[cfg(target_os = "linux")]
fn sysfs_parent(name: &str) -> Option<String> {
    let link = PathBuf::from("/sys/class/block").join(name);
    let canonical = std::fs::canonicalize(link).ok()?;
    let parent = canonical.parent()?;
    parent
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .filter(|value| value != "block" && value != "devices")
}

/// Ensures there is enough free space in the destination filesystem.
pub fn ensure_free_space(destination: &Path, required_bytes: u64) -> Result<()> {
    use fs2::available_space;

    let parent = destination
        .parent()
        .ok_or_else(|| ForensatorError::Validation("destino sin directorio padre".to_string()))?;

    let available = available_space(parent).map_err(|error| {
        ForensatorError::Validation(format!("no se pudo consultar espacio libre: {error}"))
    })?;

    // Keep a 64 MiB margin for metadata and container overhead.
    let required = required_bytes.saturating_add(64 * 1024 * 1024);
    if available < required {
        return Err(ForensatorError::Validation(format!(
            "espacio insuficiente: se requieren {} bytes y hay {} disponibles",
            required, available
        )));
    }
    Ok(())
}
