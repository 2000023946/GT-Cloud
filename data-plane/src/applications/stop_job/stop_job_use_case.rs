
use std::sync::Arc;

use crate::{
    applications::stop_job::{
        stop_job_request::StopJobRequest,
        stop_job_response::{StopJobError, StopJobResponse},
    }, infrastructure::runtime::stop_runtime::stop_runtime::StopRuntimeError, ports::{
        i_code_repository::ICodeRepository, i_working_directory_manager::IWorkingDirectoryManager, resource_manager::ResourceManager, runtime::{Runtime, RuntimeError},
    },
};

pub struct StopJobUseCase<
    R: Runtime,
    RM: ResourceManager,
    C: ICodeRepository,
    W: IWorkingDirectoryManager,
> {
    pub runtime_manager: Arc<R>,
    pub resource_manager: Arc<RM>,
    pub code_repo: Arc<C>,
    pub directory_manager: Arc<W>,
}

impl<
        R: Runtime,
        RM: ResourceManager,
        C: ICodeRepository,
        W: IWorkingDirectoryManager,
    > StopJobUseCase<R, RM, C, W>
{
    pub fn new(
        runtime_manager: Arc<R>,
        resource_manager: Arc<RM>,
        code_repo: Arc<C>,
        directory_manager: Arc<W>,
    ) -> Self {
        Self {
            runtime_manager,
            resource_manager,
            code_repo,
            directory_manager,
        }
    }

    pub fn execute(&self, request: StopJobRequest) -> StopJobResponse {
        // 1. Stop the runtime.
        if let Err(error) = self.runtime_manager.stop(request.job_id.clone()) {
            return StopJobResponse::create_error(
                Self::map_runtime_stop_error(error),
            );
        }

        // 2. Clean up the runtime.
        if let Err(error) =
            self.runtime_manager.cleanup(request.job_id.clone())
        {
            return StopJobResponse::create_error(
                StopJobError::RuntimeCleanupFailed(error),
            );
        }

        // 3. Stop resource management.
        if let Err(error) =
            self.resource_manager.stop(request.job_id.clone())
        {
            return StopJobResponse::create_error(
                StopJobError::ResourceStopFailed(format!("{error:?}")),
            );
        }


        // 5. Delete the code directory.
        let path = self
            .directory_manager
            .get_directory(&request.job_id);

        if let Err(error) = self.code_repo.delete(path) {
            return StopJobResponse::create_error(
                StopJobError::CodeDeletionFailed(format!("{error:?}")),
            );
        }

        StopJobResponse::create_success(
            "Job successfully stopped!".to_string(),
        )
    }
    pub fn map_runtime_stop_error(error: RuntimeError) -> StopJobError {
        match error {
            RuntimeError::Stop(StopRuntimeError::ProcessNotFound(job_id)) => {
                StopJobError::JobNotFound(job_id)
            }
            other => {
                StopJobError::RuntimeSystemError(format!("{other:?}"))
            }
        }
    }
}
