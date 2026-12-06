//! Unified acquisition engine: RAW, E01 and AFF4 adapters.
//!
//! Every acquisition produces an `AcquisitionManifest` with an explicit
//! verification status. The engine refuses to overwrite an existing artifact,
//! refuses to image the running system disk, and never reports an unverified
//! acquisition as verified.

pub mod aff4;
pub mod ewf;
pub mod jobs;
pub mod platform;
pub mod raw;

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use forensator_core::hash::Digests;
use forensator_core::manifest::{
    AcquisitionManifest, DestinationMetadata, SourceMetadata, ToolMetadata, VerificationStatus,
    MANIFEST_VERSION,
};
use forensator_core::signing::KeyPair;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImagingFormat {
    Raw,
    E01,
    Aff4,
}

impl ImagingFormat {
    pub fn parse(value: &str) -> Result<Self> {
        match value.to_ascii_lowercase().as_str() {
            "raw" | "dd" => Ok(ImagingFormat::Raw),
            "e01" | "ewf" => Ok(ImagingFormat::E01),
            "aff4" => Ok(ImagingFormat::Aff4),
            other => Err(ForensatorError::Validation(format!(
                "formato de imagen no soportado: {other}"
            ))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            ImagingFormat::Raw => "raw",
            ImagingFormat::E01 => "e01",
            ImagingFormat::Aff4 => "aff4",
        }
    }
}

pub struct AcquisitionRequest {
    pub source_path: PathBuf,
    pub destination_path: PathBuf,
    pub format: ImagingFormat,
    pub case_id: String,
    pub case_number: String,
    pub evidence_id: String,
    pub operator_id: String,
    pub operator_name: String,
    pub evidence_description: String,
}

pub struct AcquisitionOutcome {
    pub manifest: AcquisitionManifest,
    pub manifest_path: PathBuf,
    pub image_path: PathBuf,
    pub tool_name: String,
    pub tool_version: String,
    pub verification_status: VerificationStatus,
    pub source_digests: Option<Digests>,
}

pub fn execute(
    request: &AcquisitionRequest,
    cancel: &AtomicBool,
    signing_key: Option<&KeyPair>,
    on_progress: &(dyn Fn(u64, Option<u64>) + Send + Sync),
) -> Result<AcquisitionOutcome> {
    let source = &request.source_path;
    if !source.exists() {
        return Err(ForensatorError::Validation(format!(
            "el origen no existe: {}",
            source.display()
        )));
    }

    if request.destination_path.exists() {
        return Err(ForensatorError::Validation(format!(
            "el destino ya existe; no se sobrescribe evidencia: {}",
            request.destination_path.display()
        )));
    }

    let system_check = platform::check_system_disk(source);
    if system_check.is_system_disk {
        return Err(ForensatorError::Validation(format!(
            "se rechaza la adquisicion del disco del sistema: {}",
            system_check.detail
        )));
    }

    let source_size = platform::source_size(source);
    if let Some(size) = source_size {
        platform::ensure_free_space(&request.destination_path, size)?;
    }

    let mut limitations: Vec<String> = Vec::new();
    if !system_check.certain {
        limitations.push(format!(
            "no se pudo confirmar de forma dinamica que el origen no sea el disco del sistema: {}",
            system_check.detail
        ));
    }

    let mut source_digests: Option<Digests> = None;
    let destination_digests: Digests;
    let image_path: PathBuf;
    let tool_name: String;
    let tool_version: String;
    let tool_verification: Option<bool>;
    let verification_method: String;

    match request.format {
        ImagingFormat::Raw => {
            let result = raw::acquire_raw(source, &request.destination_path, cancel, on_progress)?;
            source_digests = Some(result.source_digests.clone());
            destination_digests = result.destination_digests;
            image_path = request.destination_path.clone();
            tool_name = "forensator-builtin-stream-copy".to_string();
            tool_version = format!("forensator-core {}", env!("CARGO_PKG_VERSION"));
            tool_verification = Some(result.verified);
            verification_method = "independent SHA-256 over the acquired byte stream and a second pass over the destination".to_string();

            if !result.verified {
                return Err(ForensatorError::Forensic(
                    "la verificacion independiente del destino fallo; la imagen no se acepta"
                        .to_string(),
                ));
            }
            if !result.source_stable {
                limitations.push(
                    "el origen cambio durante la adquisicion (tamano o fecha de modificacion); la copia representa el instante de lectura, no un estado congelado"
                        .to_string(),
                );
            }
        }
        ImagingFormat::E01 => {
            if source_size.is_none() {
                limitations.push(
                    "no se pudo determinar el tamano del origen antes de la adquisicion"
                        .to_string(),
                );
            }
            let result = ewf::acquire_e01(
                source,
                &request.destination_path,
                &request.case_number,
                &request.evidence_description,
                &request.operator_name,
                cancel,
            )?;
            image_path = result.image_path;
            destination_digests = result.destination_digests;
            tool_name = "ewfacquire".to_string();
            tool_version = result.tool_version;
            tool_verification = Some(result.verification.verified);
            verification_method = result.verification.detail;
            limitations.push(
                "el hash del contenedor E01 no es comparable con el hash del flujo de origen; la verificacion depende de ewfverify"
                    .to_string(),
            );
        }
        ImagingFormat::Aff4 => {
            let result = aff4::acquire_aff4(
                source,
                &request.destination_path,
                &request.case_number,
                &request.evidence_description,
                cancel,
            )?;
            image_path = result.image_path;
            destination_digests = result.destination_digests;
            tool_name = "aff4imager".to_string();
            tool_version = result.tool_version;
            tool_verification = Some(result.verified);
            verification_method = result.verification_detail;
            limitations.push(
                "el hash del contenedor AFF4 no es comparable con el hash del flujo de origen"
                    .to_string(),
            );
        }
    }

    let verification_status = AcquisitionManifest::classify(
        source_digests.as_ref(),
        &destination_digests,
        tool_verification,
        &mut limitations,
    );

    if verification_status == VerificationStatus::Failed {
        return Err(ForensatorError::Forensic(
            "la verificacion de la adquisicion fallo; el resultado no se registra como valido"
                .to_string(),
        ));
    }

    let timestamp = chrono::Utc::now().to_rfc3339();

    let mut manifest = AcquisitionManifest {
        manifest_version: MANIFEST_VERSION.to_string(),
        evidence_id: request.evidence_id.clone(),
        case_id: request.case_id.clone(),
        acquisition_id: uuid::Uuid::new_v4().to_string(),
        source: SourceMetadata {
            description: source.display().to_string(),
            device_model: None,
            device_serial: None,
            size_bytes: source_size,
            opened_read_only: true,
        },
        destination: DestinationMetadata {
            path: image_path.display().to_string(),
            size_bytes: destination_digests.size_bytes,
            container_format: request.format.as_str().to_string(),
            overwritten_existing: false,
        },
        tool: ToolMetadata {
            name: tool_name.clone(),
            version: tool_version.clone(),
            binary_sha256: None,
        },
        operator_id: request.operator_id.clone(),
        timestamp_utc: timestamp.clone(),
        source_hash: source_digests.clone(),
        destination_hash: destination_digests,
        verification_status,
        verification_method,
        acquisition_method: request.format.as_str().to_string(),
        known_limitations: limitations,
        custody_head_hash: None,
        notes: None,
        signature: None,
    };

    if let Some(keys) = signing_key {
        manifest
            .sign(keys, &request.operator_name, &timestamp)
            .map_err(|error| {
                ForensatorError::Forensic(format!("no se pudo firmar el manifiesto: {error}"))
            })?;
    }

    let manifest_path = manifest_path_for(&image_path);
    let canonical = manifest.canonical_bytes().map_err(|error| {
        ForensatorError::Forensic(format!("manifiesto no serializable: {error}"))
    })?;
    write_new_file(&manifest_path, &canonical)?;

    Ok(AcquisitionOutcome {
        manifest,
        manifest_path,
        image_path,
        tool_name,
        tool_version,
        verification_status,
        source_digests,
    })
}

pub fn manifest_path_for(image_path: &Path) -> PathBuf {
    let mut name = image_path
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| "acquisition".to_string());
    name.push_str(".manifest.json");
    image_path.with_file_name(name)
}

fn write_new_file(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    let mut file = options.open(path).map_err(|error| {
        ForensatorError::Validation(format!(
            "no se puede crear el manifiesto {}: {error}",
            path.display()
        ))
    })?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

/// Loads the operator signing key if configured. The key must live outside the
/// repository and database with 0600 permissions.
pub fn load_signing_key() -> Result<Option<KeyPair>> {
    let Some(path) = std::env::var_os("FORENSATOR_SIGNING_KEY") else {
        return Ok(None);
    };
    let keys = KeyPair::load_private_key(Path::new(&path)).map_err(|error| {
        ForensatorError::Validation(format!("clave de firma no utilizable: {error}"))
    })?;
    Ok(Some(keys))
}
