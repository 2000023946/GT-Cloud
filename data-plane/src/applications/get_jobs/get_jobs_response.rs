
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum GetJobsError {
    RuntimeRetrievalFailed(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GetJobsResponse {
    pub jobs: Vec<String>,
    pub is_error: bool,
    pub message: String,
    pub error: Option<GetJobsError>,
}

impl GetJobsResponse {
    pub fn create_error(error: GetJobsError) -> Self {
        let message = match &error {
            GetJobsError::RuntimeRetrievalFailed(msg) => {
                format!("Failed to retrieve jobs: {msg}")
            }
        };

        Self {
            jobs: vec![],
            is_error: true,
            message,
            error: Some(error),
        }
    }

    pub fn create_success(jobs: Vec<String>) -> Self {
        Self {
            jobs,
            is_error: false,
            message: "Jobs successfully retrieved!".to_string(),
            error: None,
        }
    }
}
