use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct  StopJobRequest {
    pub job_id: String
}