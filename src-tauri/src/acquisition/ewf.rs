//! E01 acquisition through libewf (`ewfacquire` / `ewfverify`).
//!
//! A raw copy must never be labelled E01. If libewf is unavailable the command
//! fails explicitly instead of falling back to another container format.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use forensator_core::hash::{hash_file, Digests};
use forensator_core::process::{resolve_tool, run, ToolSpec};

use crate::error::{ForensatorError, Result};

const TOOL_TIMEOUT_SECS: u64 = 24 * 60 * 60;
const VERSION_TIMEOUT_SECS: u64 = 30;

#[derive(Debug, Clone)]
pub struct ToolVerification {
    pub verified: bool,
    pub detail: String,
}

pub struct EwfAcquisition {
    pub image_path: PathBuf,
    pub destination_digests: Digests,
    pub tool_version: String,
    pub verification: ToolVerification,
    pub log_path: PathBuf,
}

fn spec(program: PathBuf) -> ToolSpec {
    ToolSpec {
        program,
        timeout: Duration::from_secs(TOOL_TIMEOUT_SECS),
        max_output_bytes: 4 * 1024 * 1024,
    }
}

fn probe_version(program: &Path) -> String {
    let spec = ToolSpec {
        program: program.to_path_buf(),
        timeout: Duration::from_secs(VERSION_TIMEOUT_SECS),
        max_output_bytes: 8192,
    };
    match run(&spec, &["-V".to_string()]) {
        Ok(output) => {
            let combined = format!("{}\n{}", output.stdout, output.stderr);
            combined
                .lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
                .unwrap_or("unknown")
                .to_string()
        }
        Err(_) => "unknown".to_string(),
    }
}

fn image_path_for(destination: &Path) -> PathBuf {
    let is_e01 = destination
        .extension()
        .map(|extension| extension.to_string_lossy().eq_ignore_ascii_case("E01"))
        .unwrap_or(false);
    if is_e01 {
        destination.to_path_buf()
    } else {
        destination.with_extension("E01")
    }
}

pub fn acquire_e01(
    source: &Path,
    destination: &Path,
    case_number: &str,
    description: &str,
    examiner: &str,
    cancel: &AtomicBool,
) -> Result<EwfAcquisition> {
    if cancel.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(ForensatorError::Forensic(
            "adquisicion cancelada antes de iniciar".to_string(),
        ));
    }

    let ewfacquire = resolve_tool("ewfacquire", &[]).map_err(|error| {
        ForensatorError::ExternalTool(format!(
            "ewfacquire no esta disponible; no se puede crear un E01 real ({error})"
        ))
    })?;
    let ewfverify = resolve_tool("ewfverify", &[]).map_err(|error| {
        ForensatorError::ExternalTool(format!(
            "ewfverify no esta disponible; no se puede verificar el E01 ({error})"
        ))
    })?;

    let image_path = image_path_for(destination);
    if image_path.exists() {
        return Err(ForensatorError::Validation(format!(
            "el destino ya existe: {}",
            image_path.display()
        )));
    }

    let stem = image_path.with_extension("");
    let log_path = destination.with_extension("ewfacquire.log");

    let args = vec![
        "-u".to_string(),
        "-f".to_string(),
        "encase6".to_string(),
        "-c".to_string(),
        "none".to_string(),
        "-b".to_string(),
        "64".to_string(),
        "-S".to_string(),
        "2GiB".to_string(),
        "-m".to_string(),
        "fixed".to_string(),
        "-M".to_string(),
        "physical".to_string(),
        "-C".to_string(),
        case_number.to_string(),
        "-D".to_string(),
        description.to_string(),
        "-e".to_string(),
        examiner.to_string(),
        "-l".to_string(),
        log_path.display().to_string(),
        "-t".to_string(),
        stem.display().to_string(),
        source.display().to_string(),
    ];

    let output = run(&spec(ewfacquire.clone()), &args)?;

    if !output.success {
        return Err(ForensatorError::ExternalTool(format!(
            "ewfacquire termino con codigo {:?}: {}",
            output.exit_code,
            output.stderr.lines().last().unwrap_or("sin detalle")
        )));
    }

    if !image_path.is_file() {
        return Err(ForensatorError::ExternalTool(format!(
            "ewfacquire no genero el contenedor esperado: {}",
            image_path.display()
        )));
    }

    if cancel.load(std::sync::atomic::Ordering::SeqCst) {
        let _ = std::fs::remove_file(&image_path);
        return Err(ForensatorError::Forensic(
            "adquisicion cancelada; el contenedor parcial fue eliminado".to_string(),
        ));
    }

    let verify_spec = spec(ewfverify.clone());
    let verification = match run(
        &verify_spec,
        &[
            "-d".to_string(),
            "sha256".to_string(),
            image_path.display().to_string(),
        ],
    ) {
        Ok(result) if result.success => ToolVerification {
            verified: true,
            detail: "ewfverify completed successfully".to_string(),
        },
        Ok(result) => ToolVerification {
            verified: false,
            detail: format!(
                "ewfverify exit code {:?}: {}",
                result.exit_code,
                result.stderr.lines().last().unwrap_or("sin detalle")
            ),
        },
        Err(error) => ToolVerification {
            verified: false,
            detail: format!("ewfverify could not run: {error}"),
        },
    };

    let destination_digests = hash_file(&image_path)?;
    let tool_version = format!(
        "ewfacquire: {} | ewfverify: {}",
        probe_version(&ewfacquire),
        probe_version(&ewfverify)
    );

    Ok(EwfAcquisition {
        image_path,
        destination_digests,
        tool_version,
        verification,
        log_path,
    })
}
