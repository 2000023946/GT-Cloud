
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum StopJobError {
    JobNotFound(String),
    RuntimeSystemError(String),
    RuntimeCleanupFailed(String),
    ResourceStopFailed(String),
    CodeDeletionFailed(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StopJobResponse {
    pub is_error: bool,
    pub message: String,
    pub error: Option<StopJobError>,
}

impl StopJobResponse {
    pub fn create_error(error: StopJobError) -> Self {
        let message = match &error {
            StopJobError::JobNotFound(msg) => {
                format!("Job not found: {msg}")
            }
            StopJobError::RuntimeSystemError(msg) => {
                format!("Runtime system error: {msg}")
            }
            StopJobError::RuntimeCleanupFailed(msg) => {
                format!("Runtime cleanup failed: {msg}")
            }
            StopJobError::ResourceStopFailed(msg) => {
                format!("Resource stop failed: {msg}")
            }
            StopJobError::CodeDeletionFailed(msg) => {
                format!("Code deletion failed: {msg}")
            }
        };

        Self {
            is_error: true,
            message,
            error: Some(error),
        }
    }

    pub fn create_success(message: String) -> Self {
        Self {
            is_error: false,
            message,
            error: None,
        }
    }
}
