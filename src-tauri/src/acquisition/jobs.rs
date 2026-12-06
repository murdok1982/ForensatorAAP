//! In-memory acquisition job registry.
//!
//! Jobs are intentionally process-local: no evidence leaves the workstation and
//! no cloud service is involved. Persistent results live in the analyses table
//! and the acquisition manifest; this registry only carries live progress and
//! the cancellation flag.

use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct JobProgress {
    pub state: String,
    pub percent: f32,
    pub bytes_processed: u64,
    pub total_bytes: Option<u64>,
    pub message: String,
    pub error: Option<String>,
}

impl Default for JobProgress {
    fn default() -> Self {
        Self {
            state: "imaging".to_string(),
            percent: 0.0,
            bytes_processed: 0,
            total_bytes: None,
            message: "adquisicion en curso".to_string(),
            error: None,
        }
    }
}

#[derive(Clone)]
pub struct JobHandle {
    pub owner_id: String,
    pub progress: Arc<Mutex<JobProgress>>,
    pub cancel: Arc<AtomicBool>,
}

impl JobHandle {
    pub fn snapshot(&self) -> JobProgress {
        self.progress
            .lock()
            .map(|value| value.clone())
            .unwrap_or_default()
    }

    pub fn set_progress(&self, processed: u64, total: Option<u64>) {
        if let Ok(mut progress) = self.progress.lock() {
            progress.bytes_processed = processed;
            progress.total_bytes = total;
            if let Some(total) = total {
                if total > 0 {
                    progress.percent = ((processed as f64 / total as f64) * 100.0) as f32;
                }
            }
        }
    }

    pub fn complete(&self, message: &str) {
        if let Ok(mut progress) = self.progress.lock() {
            progress.state = "completed".to_string();
            progress.percent = 100.0;
            progress.message = message.to_string();
        }
    }

    pub fn fail(&self, error: &str) {
        if let Ok(mut progress) = self.progress.lock() {
            progress.state = "failed".to_string();
            progress.message = "adquisicion fallida".to_string();
            progress.error = Some(error.to_string());
        }
    }

    pub fn cancelled(&self) {
        if let Ok(mut progress) = self.progress.lock() {
            progress.state = "failed".to_string();
            progress.message = "adquisicion cancelada".to_string();
            progress.error = Some("cancelada por el operador".to_string());
        }
    }
}

#[derive(Default)]
pub struct AcquisitionJobs {
    inner: Mutex<HashMap<String, JobHandle>>,
}

impl AcquisitionJobs {
    pub fn insert(&self, job_id: String, handle: JobHandle) {
        if let Ok(mut map) = self.inner.lock() {
            map.insert(job_id, handle);
        }
    }

    pub fn get(&self, job_id: &str) -> Option<JobHandle> {
        self.inner
            .lock()
            .ok()
            .and_then(|map| map.get(job_id).cloned())
    }

    pub fn remove(&self, job_id: &str) {
        if let Ok(mut map) = self.inner.lock() {
            map.remove(job_id);
        }
    }
}
