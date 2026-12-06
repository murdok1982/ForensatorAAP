use thiserror::Error;

#[derive(Error, Debug)]
pub enum ForensatorError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Authentication failed: {0}")]
    Auth(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Permission denied: {0}")]
    Permission(String),

    #[error("Forensic operation failed: {0}")]
    Forensic(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Hash computation error: {0}")]
    Hash(String),

    #[error("Report generation error: {0}")]
    Report(String),

    #[error("External tool error: {0}")]
    ExternalTool(String),

    #[error("Core integrity error: {0}")]
    Core(#[from] forensator_core::CoreError),
}

impl From<ForensatorError> for String {
    fn from(err: ForensatorError) -> Self {
        err.to_string()
    }
}

pub type Result<T> = std::result::Result<T, ForensatorError>;
