//! AFF4 acquisition.
//!
//! Only a real AFF4 imager is accepted. A raw stream renamed to `.aff4` is not
//! an AFF4 container. If no independent AFF4 verification tool is available the
//! result is reported as UNVERIFIED instead of being presented as validated.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use forensator_core::hash::{hash_file, Digests};
use forensator_core::process::{resolve_tool, run, ToolSpec};

use crate::error::{ForensatorError, Result};

const TOOL_TIMEOUT_SECS: u64 = 24 * 60 * 60;

pub struct Aff4Acquisition {
    pub image_path: PathBuf,
    pub destination_digests: Digests,
    pub tool_version: String,
    pub verified: bool,
    pub verification_detail: String,
}

pub fn acquire_aff4(
    source: &Path,
    destination: &Path,
    case_number: &str,
    description: &str,
    cancel: &AtomicBool,
) -> Result<Aff4Acquisition> {
    if cancel.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(ForensatorError::Forensic(
            "adquisicion cancelada antes de iniciar".to_string(),
        ));
    }

    let imager = resolve_tool("aff4imager", &[]).map_err(|error| {
        ForensatorError::ExternalTool(format!(
            "aff4imager no esta disponible; no se puede crear un AFF4 real ({error})"
        ))
    })?;

    let image_path = if destination
        .extension()
        .map(|extension| extension.to_string_lossy().eq_ignore_ascii_case("aff4"))
        .unwrap_or(false)
    {
        destination.to_path_buf()
    } else {
        destination.with_extension("aff4")
    };

    if image_path.exists() {
        return Err(ForensatorError::Validation(format!(
            "el destino ya existe: {}",
            image_path.display()
        )));
    }

    let spec = ToolSpec {
        program: imager.clone(),
        timeout: Duration::from_secs(TOOL_TIMEOUT_SECS),
        max_output_bytes: 4 * 1024 * 1024,
    };

    let args = vec![
        "-o".to_string(),
        image_path.display().to_string(),
        "-m".to_string(),
        "aff4".to_string(),
        "-c".to_string(),
        case_number.to_string(),
        "-d".to_string(),
        description.to_string(),
        source.display().to_string(),
    ];

    let output = run(&spec, &args)?;
    if !output.success {
        return Err(ForensatorError::ExternalTool(format!(
            "aff4imager termino con codigo {:?}: {}",
            output.exit_code,
            output.stderr.lines().last().unwrap_or("sin detalle")
        )));
    }

    if !image_path.is_file() {
        return Err(ForensatorError::ExternalTool(format!(
            "aff4imager no genero el contenedor esperado: {}",
            image_path.display()
        )));
    }

    let destination_digests = hash_file(&image_path)?;

    // Independent verification is only claimed when a verifier exists and
    // succeeds. aff4imager has no portable verify subcommand across versions.
    let (verified, verification_detail) = match resolve_tool("aff4verify", &[]) {
        Ok(verifier) => {
            let verify_spec = ToolSpec {
                program: verifier,
                timeout: Duration::from_secs(TOOL_TIMEOUT_SECS),
                max_output_bytes: 4 * 1024 * 1024,
            };
            match run(&verify_spec, &[image_path.display().to_string()]) {
                Ok(result) if result.success => {
                    (true, "aff4verify completed successfully".to_string())
                }
                Ok(result) => (
                    false,
                    format!("aff4verify exit code {:?}", result.exit_code),
                ),
                Err(error) => (false, format!("aff4verify could not run: {error}")),
            }
        }
        Err(_) => (
            false,
            "no AFF4 verification tool available; container integrity is UNVERIFIED".to_string(),
        ),
    };

    Ok(Aff4Acquisition {
        image_path,
        destination_digests,
        tool_version: "aff4imager (version not reported by the tool)".to_string(),
        verified,
        verification_detail,
    })
}
