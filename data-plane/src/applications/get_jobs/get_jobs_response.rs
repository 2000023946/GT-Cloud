use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct GetJobsResponse {
    pub jobs: Vec<String>,
    pub is_error: bool,
    pub message: String
}

impl GetJobsResponse {
    pub fn success(jobs: Vec<String>) -> Self{
        Self { jobs, is_error: false, message: "".to_string() }
    }
    pub fn error(message: String) -> Self {
        Self {jobs: vec![], is_error: true, message: message}
    }
}