use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForensicProgress {
    pub operation_id: String,
    pub operation_type: String,
    pub percent: f32,
    pub current_step: String,
    pub bytes_processed: Option<u64>,
    pub total_bytes: Option<u64>,
    pub eta_seconds: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForensicComplete {
    pub operation_id: String,
    pub operation_type: String,
    pub message: String,
    pub findings: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForensicError {
    pub operation_id: String,
    pub operation_type: String,
    pub error: String,
}

impl ForensicProgress {
    pub fn new(operation_id: &str, operation_type: &str) -> Self {
        Self {
            operation_id: operation_id.to_string(),
            operation_type: operation_type.to_string(),
            percent: 0.0,
            current_step: "Iniciando".to_string(),
            bytes_processed: None,
            total_bytes: None,
            eta_seconds: None,
        }
    }

    pub fn with_progress(mut self, percent: f32, step: &str) -> Self {
        self.percent = percent;
        self.current_step = step.to_string();
        self
    }

    pub fn with_bytes(mut self, processed: u64, total: u64) -> Self {
        self.bytes_processed = Some(processed);
        self.total_bytes = Some(total);
        if total > 0 {
            self.percent = (processed as f64 / total as f64 * 100.0) as f32;
        }
        self
    }
}

impl ForensicComplete {
    pub fn new(operation_id: &str, operation_type: &str, message: &str) -> Self {
        Self {
            operation_id: operation_id.to_string(),
            operation_type: operation_type.to_string(),
            message: message.to_string(),
            findings: None,
        }
    }

    pub fn with_findings(mut self, findings: serde_json::Value) -> Self {
        self.findings = Some(findings);
        self
    }
}

impl ForensicError {
    pub fn new(operation_id: &str, operation_type: &str, error: &str) -> Self {
        Self {
            operation_id: operation_id.to_string(),
            operation_type: operation_type.to_string(),
            error: error.to_string(),
        }
    }
}
