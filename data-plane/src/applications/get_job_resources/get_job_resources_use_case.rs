use std::sync::Arc;

use crate::{
    applications::get_job_resources::{
        get_job_resources_request::GetJobResourcesRequest,
        get_job_resources_response::{
            GetJobResourcesError,
            GetJobResourcesResponse,
        },
    },
    ports::i_resource_reader::IResourceReader,
};

pub struct GetJobResourcesUseCase<R: IResourceReader> {
    pub resource_reader: Arc<R>,
}

impl<R: IResourceReader> GetJobResourcesUseCase<R> {
    pub fn new(resource_reader: Arc<R>) -> Self {
        Self { resource_reader }
    }

    pub fn execute(
        &self,
        request: GetJobResourcesRequest,
    ) -> GetJobResourcesResponse {
        let resource_path = format!(
            "/sys/fs/cgroup/gt-cloud/{}",
            request.job_id
        );

        let cpu_usage = match self.resource_reader.read_cpu(resource_path.clone()) {
            Ok(value) => value,
            Err(error) => {
                return GetJobResourcesResponse::create_error(
                    GetJobResourcesError::CpuRetrievalFailed(format!("{error:?}")),
                );
            }
        };

        let memory_usage = match self.resource_reader.read_memory(resource_path) {
            Ok(value) => value,
            Err(error) => {
                return GetJobResourcesResponse::create_error(
                    GetJobResourcesError::MemoryRetrievalFailed(format!("{error:?}")),
                );
            }
        };

        GetJobResourcesResponse::create_success(
            cpu_usage as f32,
            memory_usage as f32,
        )
    }
}