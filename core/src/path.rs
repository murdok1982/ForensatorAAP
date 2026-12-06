//! Single path-authorization service.
//!
//! All filesystem access originating from a Tauri command must pass through
//! this module. It canonicalizes paths, resolves symlinks for reads, refuses
//! symlinked write targets, enforces authorised roots for writes and keeps
//! sensitive system artifacts behind an explicit permission instead of a
//! blanket filename blacklist.
//!
//! Residual risk: path validation and the subsequent open are two operations.
//! A local attacker able to replace a directory with a symlink between both
//! steps could win a TOCTOU race. Callers should keep the validated canonical
//! path, open files immediately and, where the platform allows it, verify the
//! opened file identity (`dev`/`ino`) after opening.

use std::path::{Component, Path, PathBuf};

use crate::error::{CoreError, Result};

#[derive(Debug, Clone)]
pub struct PathPolicy {
    /// Roots allowed for reading. An empty list means "any existing path that
    /// is not a protected system artifact"; writes always require roots.
    pub read_roots: Vec<PathBuf>,
    pub write_roots: Vec<PathBuf>,
    pub allow_sensitive: bool,
}

impl PathPolicy {
    pub fn new(read_roots: Vec<PathBuf>, write_roots: Vec<PathBuf>) -> Self {
        Self {
            read_roots,
            write_roots,
            allow_sensitive: false,
        }
    }

    pub fn with_sensitive_access(mut self, allowed: bool) -> Self {
        self.allow_sensitive = allowed;
        self
    }

    pub fn resolve_read(&self, input: &str) -> Result<PathBuf> {
        let absolute = absolute_path(input)?;
        let canonical = std::fs::canonicalize(&absolute)
            .map_err(|error| CoreError::InvalidPath(format!("{input}: {error}")))?;

        if !canonical.is_file() && !canonical.is_dir() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::FileTypeExt;
                let metadata = std::fs::metadata(&canonical)?;
                if !metadata.file_type().is_block_device() {
                    return Err(CoreError::InvalidPath(format!(
                        "{input}: not a regular file, directory or block device"
                    )));
                }
            }
            #[cfg(not(unix))]
            {
                return Err(CoreError::InvalidPath(format!(
                    "{input}: not a regular file or directory"
                )));
            }
        }

        if !self.allow_sensitive && is_sensitive(&canonical) {
            return Err(CoreError::SensitivePath(canonical.display().to_string()));
        }

        if !self.read_roots.is_empty() && !within_any(&canonical, &self.read_roots) {
            return Err(CoreError::PathOutsideRoots(canonical.display().to_string()));
        }

        Ok(canonical)
    }

    /// Resolves a directory for creation. The parent must exist and resolve
    /// inside an authorised write root; an existing target must be a real
    /// directory (not a symlink).
    pub fn resolve_write_dir(&self, input: &str) -> Result<PathBuf> {
        if self.write_roots.is_empty() {
            return Err(CoreError::PathOutsideRoots(
                "no write roots are configured; refusing to create directories".to_string(),
            ));
        }

        let absolute = absolute_path(input)?;
        if absolute.exists() {
            let canonical = std::fs::canonicalize(&absolute)?;
            let metadata = std::fs::symlink_metadata(&absolute)?;
            if metadata.file_type().is_symlink() {
                return Err(CoreError::Symlink(canonical.display().to_string()));
            }
            if !metadata.is_dir() {
                return Err(CoreError::InvalidPath(format!(
                    "{}: not a directory",
                    canonical.display()
                )));
            }
            if !within_any(&canonical, &self.write_roots) {
                return Err(CoreError::PathOutsideRoots(canonical.display().to_string()));
            }
            return Ok(canonical);
        }

        let parent = absolute
            .parent()
            .ok_or_else(|| CoreError::InvalidPath(format!("{input}: missing parent")))?;
        let parent_canonical = std::fs::canonicalize(parent)
            .map_err(|error| CoreError::InvalidPath(format!("{}: {error}", parent.display())))?;
        let name = absolute
            .file_name()
            .ok_or_else(|| CoreError::InvalidPath(format!("{input}: missing directory name")))?;
        let target = parent_canonical.join(name);

        if !within_any(&target, &self.write_roots) {
            return Err(CoreError::PathOutsideRoots(target.display().to_string()));
        }

        Ok(target)
    }

    /// Resolves a destination path. The final component may not exist, but its
    /// parent must exist and resolve inside an authorised write root.
    pub fn resolve_write(&self, input: &str, overwrite: bool) -> Result<PathBuf> {
        if self.write_roots.is_empty() {
            return Err(CoreError::PathOutsideRoots(
                "no write roots are configured; refusing to write".to_string(),
            ));
        }

        let absolute = absolute_path(input)?;
        let file_name = absolute
            .file_name()
            .ok_or_else(|| CoreError::InvalidPath(format!("{input}: missing file name")))?;

        let parent = absolute
            .parent()
            .ok_or_else(|| CoreError::InvalidPath(format!("{input}: missing parent")))?;
        let parent_canonical = std::fs::canonicalize(parent)
            .map_err(|error| CoreError::InvalidPath(format!("{}: {error}", parent.display())))?;

        if !parent_canonical.is_dir() {
            return Err(CoreError::InvalidPath(format!(
                "{}: parent is not a directory",
                parent.display()
            )));
        }

        let target = parent_canonical.join(file_name);

        if !within_any(&target, &self.write_roots) {
            return Err(CoreError::PathOutsideRoots(target.display().to_string()));
        }

        if !self.allow_sensitive && is_sensitive(&target) {
            return Err(CoreError::SensitivePath(target.display().to_string()));
        }

        match std::fs::symlink_metadata(&target) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() {
                    return Err(CoreError::Symlink(target.display().to_string()));
                }
                if metadata.is_dir() {
                    return Err(CoreError::InvalidPath(format!(
                        "{}: destination is a directory",
                        target.display()
                    )));
                }
                if !overwrite {
                    return Err(CoreError::DestinationExists(target.display().to_string()));
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(CoreError::InvalidPath(format!(
                    "{}: {error}",
                    target.display()
                )))
            }
        }

        Ok(target)
    }
}

fn absolute_path(input: &str) -> Result<PathBuf> {
    if input.trim().is_empty() {
        return Err(CoreError::InvalidPath("empty path".to_string()));
    }
    if input.contains('\0') {
        return Err(CoreError::InvalidPath("path contains NUL byte".to_string()));
    }
    let path = Path::new(input);
    if !path.is_absolute() {
        return Err(CoreError::InvalidPath(format!(
            "{input}: an absolute path is required"
        )));
    }
    for component in path.components() {
        if matches!(component, Component::ParentDir) {
            return Err(CoreError::InvalidPath(format!(
                "{input}: parent directory traversal is not accepted"
            )));
        }
    }
    Ok(path.to_path_buf())
}

fn within_any(path: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| {
        let canonical_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.clone());
        path.starts_with(&canonical_root)
    })
}

/// Normalises separators so Windows and POSIX sensitive paths are recognised
/// regardless of the host used to inspect an exported artifact.
fn normalized(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/").to_lowercase()
}

pub fn is_sensitive(path: &Path) -> bool {
    let value = normalized(path);
    let trimmed = value.trim_end_matches('/');

    const EXACT: &[&str] = &[
        "/etc/shadow",
        "/etc/gshadow",
        "/etc/master.passwd",
        "/etc/sudoers",
        "/windows/system32/config/sam",
        "/windows/system32/config/security",
        "/windows/system32/config/system",
        "/windows/system32/config/software",
        "/windows/system32/config/default",
    ];
    if EXACT.contains(&trimmed) {
        return true;
    }

    // Registry hives and shadow copies are sensitive wherever they are mounted
    // from (for example a forensic image mounted read-only).
    const FILE_NAMES: &[&str] = &[
        "sam", "security", "system", "software", "shadow", "gshadow", "sudoers",
    ];
    let file_name = trimmed.rsplit('/').next().unwrap_or_default();
    let parent_is_config = trimmed.contains("/config/");
    let parent_is_etc = trimmed.contains("/etc/");
    FILE_NAMES
        .iter()
        .any(|candidate| file_name == *candidate && (parent_is_config || parent_is_etc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    struct TempTree {
        root: PathBuf,
    }

    impl TempTree {
        fn new(label: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("forensator-{label}-{}", uuid::Uuid::new_v4()));
            fs::create_dir_all(&root).unwrap();
            Self { root }
        }

        fn file(&self, name: &str) -> PathBuf {
            let path = self.root.join(name);
            let mut handle = fs::File::create(&path).unwrap();
            handle.write_all(b"forensic fixture").unwrap();
            path
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn reads_inside_roots_are_allowed() {
        let tree = TempTree::new("read-ok");
        let file = tree.file("evidence.img");
        let policy = PathPolicy::new(vec![tree.root.clone()], vec![]);
        assert_eq!(
            policy.resolve_read(file.to_str().unwrap()).unwrap(),
            file.canonicalize().unwrap()
        );
    }

    #[test]
    fn reads_outside_roots_are_rejected() {
        let tree = TempTree::new("read-outside");
        let file = tree.file("evidence.img");
        let other = TempTree::new("other");
        let policy = PathPolicy::new(vec![other.root.clone()], vec![]);
        assert!(matches!(
            policy.resolve_read(file.to_str().unwrap()),
            Err(CoreError::PathOutsideRoots(_))
        ));
    }

    #[test]
    fn writes_outside_roots_are_rejected() {
        let tree = TempTree::new("write-outside");
        let other = TempTree::new("write-other");
        let policy = PathPolicy::new(vec![], vec![tree.root.clone()]);
        let target = other.root.join("image.raw");
        assert!(matches!(
            policy.resolve_write(target.to_str().unwrap(), false),
            Err(CoreError::PathOutsideRoots(_))
        ));
    }

    #[test]
    fn overwrite_requires_explicit_flag() {
        let tree = TempTree::new("overwrite");
        let existing = tree.file("image.raw");
        let policy = PathPolicy::new(vec![], vec![tree.root.clone()]);
        assert!(matches!(
            policy.resolve_write(existing.to_str().unwrap(), false),
            Err(CoreError::DestinationExists(_))
        ));
        assert!(policy
            .resolve_write(existing.to_str().unwrap(), true)
            .is_ok());
    }

    #[test]
    fn traversal_is_rejected() {
        let tree = TempTree::new("traversal");
        let policy = PathPolicy::new(vec![], vec![tree.root.clone()]);
        let target = format!("{}/../escape.raw", tree.root.display());
        assert!(matches!(
            policy.resolve_write(&target, false),
            Err(CoreError::InvalidPath(_))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_write_target_is_rejected() {
        use std::os::unix::fs::symlink;
        let tree = TempTree::new("symlink-write");
        let outside = TempTree::new("symlink-outside");
        let real = outside.file("real.raw");
        let link = tree.root.join("link.raw");
        symlink(&real, &link).unwrap();
        let policy = PathPolicy::new(vec![], vec![tree.root.clone()]);
        assert!(matches!(
            policy.resolve_write(link.to_str().unwrap(), true),
            Err(CoreError::Symlink(_))
        ));
    }

    #[test]
    fn sensitive_artifacts_require_explicit_access() {
        let policy = PathPolicy::new(vec![], vec![]);
        assert!(is_sensitive(Path::new("/etc/shadow")));
        assert!(is_sensitive(Path::new(
            "C:\\Windows\\System32\\config\\SAM"
        )));
        assert!(!is_sensitive(Path::new("/tmp/case01/shadow")));
        assert!(!policy.allow_sensitive);
    }

    #[test]
    fn relative_paths_are_rejected() {
        let policy = PathPolicy::new(vec![], vec![std::env::temp_dir()]);
        assert!(matches!(
            policy.resolve_write("relative/image.raw", false),
            Err(CoreError::InvalidPath(_))
        ));
    }
}
