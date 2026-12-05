use std::sync::Arc;

use crate::{
    applications::stop_job::{
        stop_job_request::StopJobRequest,
        stop_job_response::StopJobResponse,
    },
    infrastructure::runtime::helpers::working_directory_manager::WorkingDirectoryManager,
    ports::{
        i_code_repository::ICodeRepository,
        resource_manager::ResourceManager,
        runtime::Runtime,
    },
};

pub struct StopJobUseCase<
    R: Runtime,
    RM: ResourceManager,
    C: ICodeRepository,
> {
    pub runtime_manager: Arc<R>,
    pub resource_manager: Arc<RM>,
    pub code_repo: Arc<C>,
    pub directory_manager: Arc<WorkingDirectoryManager>,
}

impl<R: Runtime, RM: ResourceManager, C: ICodeRepository>
    StopJobUseCase<R, RM, C>
{
    pub fn new(
        runtime_manager: Arc<R>,
        resource_manager: Arc<RM>,
        code_repo: Arc<C>,
        directory_manager: Arc<WorkingDirectoryManager>,
    ) -> Self {
        Self {
            runtime_manager,
            resource_manager,
            code_repo,
            directory_manager,
        }
    }

    pub fn execute(&self, request: StopJobRequest) -> StopJobResponse {
        match self.runtime_manager.stop(request.job_id.clone()) {
            Ok(_) => {}
            Err(err) => return StopJobResponse::error(err.to_string()),
        }

        match self.runtime_manager.cleanup(request.job_id.clone()) {
            Ok(_) => {}
            Err(err) => return StopJobResponse::error(err.to_string()),
        }

        match self.resource_manager.stop(request.job_id.clone()) {
            Ok(_) => {}
            Err(err) => return StopJobResponse::error(err.to_string()),
        }

        match self.resource_manager.cleanup(request.job_id.clone()) {
            Ok(_) => {}
            Err(err) => return StopJobResponse::error(err.to_string()),
        }

        // Delete the code after the job has been stopped and cleaned up.
        let path = self.directory_manager.get_directory(&request.job_id);

        match self.code_repo.delete(path) {
            Ok(_) => {}
            Err(err) => return StopJobResponse::error(err.to_string()),
        }

        StopJobResponse::success()
    }
}