use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("invalid path: {0}")]
    InvalidPath(String),

    #[error("path is outside the authorised roots: {0}")]
    PathOutsideRoots(String),

    #[error("refusing to overwrite existing destination: {0}")]
    DestinationExists(String),

    #[error("symlink traversal is not permitted for this operation: {0}")]
    Symlink(String),

    #[error("sensitive evidence requires explicit authorisation: {0}")]
    SensitivePath(String),

    #[error("invalid lifecycle transition: {0} -> {1}")]
    InvalidTransition(String, String),

    #[error("integrity verification failed: {0}")]
    Integrity(String),

    #[error("signature error: {0}")]
    Signature(String),

    #[error("external tool error: {0}")]
    Tool(String),

    #[error("external tool timed out after {0} ms")]
    Timeout(u64),

    #[error("permission denied: {0}")]
    Permission(String),

    #[error("invalid input: {0}")]
    Validation(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;
