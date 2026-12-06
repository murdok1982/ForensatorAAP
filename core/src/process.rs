//! Controlled external process execution.
//!
//! Rules enforced here:
//! * no shell is ever spawned;
//! * the executable must be an absolute, canonical path to a real file;
//! * arguments are passed as distinct OS arguments, never concatenated into a
//!   command line;
//! * a hard timeout kills the child;
//! * stdout/stderr are capped so a malicious tool cannot exhaust memory.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use wait_timeout::ChildExt;

use crate::error::{CoreError, Result};

#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub program: PathBuf,
    pub timeout: Duration,
    pub max_output_bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolOutput {
    pub exit_code: Option<i32>,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub stdout_truncated: bool,
    pub stderr_truncated: bool,
    pub duration_ms: u128,
}

pub fn resolve_tool(name_or_path: &str, extra_dirs: &[PathBuf]) -> Result<PathBuf> {
    if name_or_path.trim().is_empty() {
        return Err(CoreError::Tool("empty tool name".to_string()));
    }

    let candidate = Path::new(name_or_path);
    if candidate.is_absolute() || name_or_path.contains('/') || name_or_path.contains('\\') {
        return validate_executable(candidate);
    }

    let mut directories: Vec<PathBuf> = extra_dirs.to_vec();
    if let Some(path) = std::env::var_os("PATH") {
        directories.extend(std::env::split_paths(&path));
    }

    for directory in directories {
        let candidate = directory.join(name_or_path);
        if candidate.is_file() {
            if let Ok(validated) = validate_executable(&candidate) {
                return Ok(validated);
            }
        }
    }

    Err(CoreError::Tool(format!(
        "{name_or_path}: executable not found; install the tool or configure its absolute path"
    )))
}

fn validate_executable(path: &Path) -> Result<PathBuf> {
    let canonical = std::fs::canonicalize(path)
        .map_err(|error| CoreError::Tool(format!("{}: {error}", path.display())))?;
    let metadata = std::fs::metadata(&canonical)?;
    if !metadata.is_file() {
        return Err(CoreError::Tool(format!(
            "{}: not a regular file",
            canonical.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(CoreError::Tool(format!(
                "{}: file is not executable",
                canonical.display()
            )));
        }
    }
    Ok(canonical)
}

pub fn run(spec: &ToolSpec, args: &[String]) -> Result<ToolOutput> {
    let program = validate_executable(&spec.program)?;
    let started = Instant::now();

    let mut child = Command::new(&program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| CoreError::Tool(format!("{}: {error}", program.display())))?;

    let stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| CoreError::Tool("stdout pipe unavailable".to_string()))?;
    let stderr_pipe = child
        .stderr
        .take()
        .ok_or_else(|| CoreError::Tool("stderr pipe unavailable".to_string()))?;

    let limit = spec.max_output_bytes;
    let stdout_reader = std::thread::spawn(move || read_capped(stdout_pipe, limit));
    let stderr_reader = std::thread::spawn(move || read_capped(stderr_pipe, limit));

    let status = match child
        .wait_timeout(spec.timeout)
        .map_err(|error| CoreError::Tool(format!("wait failed: {error}")))?
    {
        Some(status) => status,
        None => {
            let _ = child.kill();
            let _ = child.wait();
            let _ = stdout_reader.join();
            let _ = stderr_reader.join();
            return Err(CoreError::Timeout(spec.timeout.as_millis() as u64));
        }
    };

    let (stdout, stdout_truncated) = stdout_reader
        .join()
        .map_err(|_| CoreError::Tool("stdout reader panicked".to_string()))?;
    let (stderr, stderr_truncated) = stderr_reader
        .join()
        .map_err(|_| CoreError::Tool("stderr reader panicked".to_string()))?;

    Ok(ToolOutput {
        exit_code: status.code(),
        success: status.success(),
        stdout,
        stderr,
        stdout_truncated,
        stderr_truncated,
        duration_ms: started.elapsed().as_millis(),
    })
}

fn read_capped<R: Read>(mut reader: R, limit: usize) -> (String, bool) {
    let mut collected: Vec<u8> = Vec::new();
    let mut truncated = false;
    let mut buffer = [0u8; 8192];

    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                let remaining = limit.saturating_sub(collected.len());
                if remaining == 0 {
                    truncated = true;
                    continue;
                }
                let take = remaining.min(read);
                collected.extend_from_slice(&buffer[..take]);
                if take < read {
                    truncated = true;
                }
            }
            Err(_) => break,
        }
    }

    // Output from forensic tools is expected to be UTF-8; lossy conversion is
    // explicit and marks non-UTF-8 bytes with U+FFFD.
    (String::from_utf8_lossy(&collected).to_string(), truncated)
}

#[cfg(unix)]
#[cfg(test)]
mod tests {
    use super::*;

    fn spec(program: &str, timeout_ms: u64, max: usize) -> ToolSpec {
        ToolSpec {
            program: PathBuf::from(program),
            timeout: Duration::from_millis(timeout_ms),
            max_output_bytes: max,
        }
    }

    #[test]
    fn arguments_are_not_shell_interpreted() {
        let output = run(
            &spec("/bin/echo", 5_000, 1024),
            &["hello; rm -rf /".to_string(), "$(id)".to_string()],
        )
        .unwrap();
        assert!(output.success);
        assert!(output.stdout.contains("hello; rm -rf /"));
        assert!(output.stdout.contains("$(id)"));
    }

    #[test]
    fn timeout_kills_the_process() {
        let error = run(&spec("/bin/sleep", 150, 1024), &["5".to_string()]).unwrap_err();
        assert!(matches!(error, CoreError::Timeout(_)));
    }

    #[test]
    fn output_is_capped() {
        let output = run(
            &spec("/bin/echo", 5_000, 8),
            &["0123456789abcdef".to_string()],
        )
        .unwrap();
        assert!(output.stdout_truncated);
        assert!(output.stdout.len() <= 8);
    }

    #[test]
    fn relative_tools_are_rejected() {
        assert!(validate_executable(Path::new("dd")).is_err());
    }

    #[test]
    fn non_executable_file_is_rejected() {
        let path = std::env::temp_dir().join(format!("forensator-tool-{}", uuid::Uuid::new_v4()));
        std::fs::write(&path, b"not a program").unwrap();
        let result = validate_executable(&path);
        let _ = std::fs::remove_file(&path);
        assert!(result.is_err());
    }
}
