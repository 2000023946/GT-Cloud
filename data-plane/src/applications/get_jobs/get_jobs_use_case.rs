
use std::sync::Arc;

use crate::{
    applications::get_jobs::get_jobs_response::{
        GetJobsError,
        GetJobsResponse,
    },
    ports::runtime::Runtime,
};

pub struct GetJobsUseCase<R: Runtime> {
    pub runtime: Arc<R>,
}

impl<R: Runtime> GetJobsUseCase<R> {
    pub fn new(runtime: Arc<R>) -> Self {
        Self { runtime }
    }

    pub fn execute(&self) -> GetJobsResponse {
        match self.runtime.get_jobs() {
            Ok(jobs) => GetJobsResponse::create_success(jobs),

            Err(error) => GetJobsResponse::create_error(
                GetJobsError::RuntimeRetrievalFailed(error),
            ),
        }
    }
}
