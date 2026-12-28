
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum StartJobError {
    JobCreationFailed(String),
    CodeRepositoryFailed(String),
    ResourceConfigurationFailed(String),
    RuntimeConfigurationFailed(String),
    RuntimeStartFailed(String),
    GetPidFailed(String),
    ResourceStartFailed(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StartJobResponse {
    pub is_error: bool,
    pub message: String,
    pub error: Option<StartJobError>,
}

impl StartJobResponse {
    pub fn create_error(error: StartJobError) -> Self {
        let message = match &error {
            StartJobError::JobCreationFailed(msg) => {
                format!("Job creation failed: {msg}")
            }
            StartJobError::CodeRepositoryFailed(msg) => {
                format!("Code repository failed: {msg}")
            }
            StartJobError::ResourceConfigurationFailed(msg) => {
                format!("Resource configuration failed: {msg}")
            }
            StartJobError::RuntimeConfigurationFailed(msg) => {
                format!("Runtime configuration failed: {msg}")
            }
            StartJobError::RuntimeStartFailed(msg) => {
                format!("Runtime start failed: {msg}")
            }
            StartJobError::GetPidFailed(msg) => {
                format!("Getting process ID failed: {msg}")
            }
            StartJobError::ResourceStartFailed(msg) => {
                format!("Resource start failed: {msg}")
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
