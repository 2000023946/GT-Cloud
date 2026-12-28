use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum GetJobLogsError {
    DirectoryCreationFailed(String),
    StderrRetrievalFailed(String),
    StdoutRetrievalFailed(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GetJobLogsResponse {
    pub is_error: bool,
    pub message: String,
    pub stdout: String,
    pub stderr: String,
    pub error: Option<GetJobLogsError>,
}

impl GetJobLogsResponse {
    pub fn create_success(stdout: String, stderr: String) -> Self {
        Self {
            is_error: false,
            message: "Job logs successfully retrieved!".to_string(),
            stdout,
            stderr,
            error: None,
        }
    }

    pub fn create_error(error: GetJobLogsError) -> Self {
        let message = match &error {
            GetJobLogsError::DirectoryCreationFailed(msg) => {
                format!("Working directory creation failed: {msg}")
            }
            GetJobLogsError::StderrRetrievalFailed(msg) => {
                format!("Stderr retrieval failed: {msg}")
            }
            GetJobLogsError::StdoutRetrievalFailed(msg) => {
                format!("Stdout retrieval failed: {msg}")
            }
        };

        Self {
            is_error: true,
            message,
            stdout: String::new(),
            stderr: String::new(),
            error: Some(error),
        }
    }
}