use crate::{applications::get_job_resources::{get_job_resources_request::GetJobResourcesRequest, get_job_resources_response::GetJobResourcesResponse}, ports::resource_manager::ResourceManager};

pub struct GetJobResourcesUseCase<R: ResourceManager> {
    pub resource_manager: R
}

impl<R: ResourceManager> GetJobResourcesUseCase<R> {
    pub fn execute(&self, _request: GetJobResourcesRequest) -> GetJobResourcesResponse {
        GetJobResourcesResponse::error("resource monitoring is not supported".to_string())
    }
}

