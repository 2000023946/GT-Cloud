use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum GetJobResourcesError {
    CpuRetrievalFailed(String),
    MemoryRetrievalFailed(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GetJobResourcesResponse {
    pub cpu_usage: f32,
    pub memory_usage: f32,
    pub is_error: bool,
    pub message: String,
    pub error: Option<GetJobResourcesError>,
}

impl GetJobResourcesResponse {
    pub fn create_success(cpu_usage: f32, memory_usage: f32) -> Self {
        Self {
            cpu_usage,
            memory_usage,
            is_error: false,
            message: "Job resources successfully retrieved!".to_string(),
            error: None,
        }
    }

    pub fn create_error(error: GetJobResourcesError) -> Self {
        let message = match &error {
            GetJobResourcesError::CpuRetrievalFailed(msg) => {
                format!("CPU usage retrieval failed: {msg}")
            }
            GetJobResourcesError::MemoryRetrievalFailed(msg) => {
                format!("Memory usage retrieval failed: {msg}")
            }
        };

        Self {
            cpu_usage: 0.0,
            memory_usage: 0.0,
            is_error: true,
            message,
            error: Some(error),
        }
    }
}