use crate::{applications::get_jobs::get_jobs_response::GetJobsResponse, ports::runtime::Runtime};

pub struct GetJobsUseCase<R: Runtime> {
    pub runtime: R
}

impl<R: Runtime> GetJobsUseCase<R> {
    pub fn exeucte(&self) -> GetJobsResponse {
        //check all the jbos from theruntime and return that list basically
        match self.runtime.get_jobs() {
            Ok(jobs) => {
                return GetJobsResponse::success(jobs);
            }
            Err(err) => {
                return GetJobsResponse::error(err.to_string())
            }
        }
    }
}