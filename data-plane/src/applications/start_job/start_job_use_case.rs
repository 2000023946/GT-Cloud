<<<<<<< HEAD

use crate::applications::start_job::start_job_response::StartJobError;
use crate::applications::start_job::{
    start_job_request::StartJobRequest,
    start_job_response::StartJobResponse,
};
use crate::domain::globals::globals::WORKING_DIRECTORY_ROOT;
use crate::domain::job::Job;
use crate::ports::i_code_repository::ICodeRepository;
use crate::ports::resource_manager::ResourceManager;
use crate::ports::runtime::Runtime;

use std::sync::Arc;

pub struct StartJobUseCase<
    RM: ResourceManager,
    R: Runtime,
    C: ICodeRepository,
> {
    pub resource_manager: Arc<RM>,
    pub runtime_manager: Arc<R>,
    pub code_repository: Arc<C>,
}

impl<RM: ResourceManager, R: Runtime, C: ICodeRepository>
    StartJobUseCase<RM, R, C>
{
    pub fn new(
        resource_manager: Arc<RM>,
        runtime_manager: Arc<R>,
        code_repository: Arc<C>,
    ) -> Self {
        Self {
            resource_manager,
            runtime_manager,
            code_repository,
        }
    }

    pub fn start_job(&self, request: StartJobRequest) -> StartJobResponse {
        // 1. Create the job.
        let job = match Job::new(
            request.id.clone(),
            request.name,
            request.cpu,
            request.memory,
            request.path.clone(),
            request.command,
            request.environment,
        ) {
            Ok(job) => job,
            Err(error) => {
                return StartJobResponse::create_error(
                    StartJobError::JobCreationFailed(format!("{error:?}")),
                );
            }
        };

        // 2. Save the code.
        if let Err(error) = self
            .code_repository
            .create(request.file, request.path, request.id.clone())
        {
            return StartJobResponse::create_error(
                StartJobError::CodeRepositoryFailed(format!("{error:?}")),
            );
        }

        // 3. Configure resources.
        if let Err(error) = self.resource_manager.configure(&job) {
            return StartJobResponse::create_error(
                StartJobError::ResourceConfigurationFailed(format!("{error:?}")),
            );
        }

        // 4. Configure the runtime.
        if let Err(error) = self.runtime_manager.configure(&job) {
            return StartJobResponse::create_error(
                StartJobError::RuntimeConfigurationFailed(format!("{error:?}")),
            );
        }

        // 5. Start the runtime.
        if let Err(error) = self.runtime_manager.start(&job) {
            return StartJobResponse::create_error(
                StartJobError::RuntimeStartFailed(format!("{error:?}")),
            );
        }

        // 6. Retrieve the process ID.
        let pid = match self.runtime_manager.get_pid(&job) {
            Ok(pid) => pid,
            Err(error) => {
                return StartJobResponse::create_error(
                    StartJobError::GetPidFailed(error),
                );
            }
        };

        // 7. Start resource management.
        if let Err(error) = self.resource_manager.start(&job, pid) {
            return StartJobResponse::create_error(
                StartJobError::ResourceStartFailed(format!("{error:?}")),
            );
        }

        // 8. Return success.
        StartJobResponse::create_success(
            "Job successfully started!".to_owned(),
        )
    }
}
=======

use crate::applications::start_job::start_job_response::StartJobError;
use crate::applications::start_job::{
    start_job_request::StartJobRequest,
    start_job_response::StartJobResponse,
};
use crate::domain::globals::globals::WORKING_DIRECTORY_ROOT;
use crate::domain::job::Job;
use crate::ports::i_code_repository::ICodeRepository;
use crate::ports::resource_manager::ResourceManager;
use crate::ports::runtime::Runtime;

use std::sync::Arc;

/// Steps already finished when a later step fails, in execution order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum RollbackStage {
    CodeSaved,
    ResourcesConfigured,
    RuntimeConfigured,
    ProcessStarted,
}

pub struct StartJobUseCase<
    RM: ResourceManager,
    R: Runtime,
    C: ICodeRepository,
> {
    pub resource_manager: Arc<RM>,
    pub runtime_manager: Arc<R>,
    pub code_repository: Arc<C>,
}

impl<RM: ResourceManager, R: Runtime, C: ICodeRepository>
    StartJobUseCase<RM, R, C>
{
    pub fn new(
        resource_manager: Arc<RM>,
        runtime_manager: Arc<R>,
        code_repository: Arc<C>,
    ) -> Self {
        Self {
            resource_manager,
            runtime_manager,
            code_repository,
        }
    }

    pub fn start_job(&self, request: StartJobRequest) -> StartJobResponse {
        // 1. Create the job.
        let job = match Job::new(
            request.id.clone(),
            request.name,
            request.cpu,
            request.memory,
            request.path.clone(),
            request.command,
            request.environment,
        ) {
            Ok(job) => job,
            Err(error) => {
                return StartJobResponse::create_error(
                    StartJobError::JobCreationFailed(format!("{error:?}")),
                );
            }
        };

        // Reject a job id that is already running, so a failed start never
        // rolls back another job.
        match self.runtime_manager.get_jobs() {
            Ok(jobs) if jobs.contains(&job.id) => {
                return StartJobResponse::create_error(
                    StartJobError::JobCreationFailed(format!(
                        "Job {} already exists",
                        job.id
                    )),
                );
            }
            _ => {}
        }

        // 2. Save the code.
        if let Err(error) = self
            .code_repository
            .create(request.file, request.path, request.id.clone())
        {
            return StartJobResponse::create_error(
                StartJobError::CodeRepositoryFailed(format!("{error:?}")),
            );
        }

        // 3. Configure resources.
        if let Err(error) = self.resource_manager.configure(&job) {
            self.rollback(&job.id, RollbackStage::CodeSaved);
            return StartJobResponse::create_error(
                StartJobError::ResourceConfigurationFailed(format!("{error:?}")),
            );
        }

        // 4. Configure the runtime.
        if let Err(error) = self.runtime_manager.configure(&job) {
            self.rollback(&job.id, RollbackStage::ResourcesConfigured);
            return StartJobResponse::create_error(
                StartJobError::RuntimeConfigurationFailed(format!("{error:?}")),
            );
        }

        // 5. Start the runtime.
        if let Err(error) = self.runtime_manager.start(&job) {
            self.rollback(&job.id, RollbackStage::RuntimeConfigured);
            return StartJobResponse::create_error(
                StartJobError::RuntimeStartFailed(format!("{error:?}")),
            );
        }

        // 6. Retrieve the process ID.
        let pid = match self.runtime_manager.get_pid(&job) {
            Ok(pid) => pid,
            Err(error) => {
                self.rollback(&job.id, RollbackStage::ProcessStarted);
                return StartJobResponse::create_error(
                    StartJobError::GetPidFailed(error),
                );
            }
        };

        // 7. Start resource management.
        if let Err(error) = self.resource_manager.start(&job, pid) {
            self.rollback(&job.id, RollbackStage::ProcessStarted);
            return StartJobResponse::create_error(
                StartJobError::ResourceStartFailed(format!("{error:?}")),
            );
        }

        // 8. Return success.
        StartJobResponse::create_success(
            "Job successfully started!".to_owned(),
        )
    }

    /// Undoes the finished steps in reverse order. A failed undo step is
    /// only logged, so the caller still returns the original error.
    fn rollback(&self, job_id: &str, stage: RollbackStage) {
        if stage >= RollbackStage::ProcessStarted {
            if let Err(error) =
                self.runtime_manager.stop(job_id.to_string())
            {
                println!(
                    "[StartJobUseCase] Rollback runtime stop failed: {error:?}"
                );
            }
        }

        if stage >= RollbackStage::RuntimeConfigured {
            if let Err(error) =
                self.runtime_manager.cleanup(job_id.to_string())
            {
                println!(
                    "[StartJobUseCase] Rollback runtime cleanup failed: {error}"
                );
            }
        }

        if stage >= RollbackStage::ResourcesConfigured {
            if let Err(error) =
                self.resource_manager.stop(job_id.to_string())
            {
                println!(
                    "[StartJobUseCase] Rollback resource stop failed: {error:?}"
                );
            }
        }

        let directory = format!(
            "{}/{}",
            WORKING_DIRECTORY_ROOT.trim_end_matches('/'),
            job_id
        );

        if let Err(error) = self.code_repository.delete(directory) {
            println!(
                "[StartJobUseCase] Rollback code deletion failed: {error:?}"
            );
        }
    }
}
>>>>>>> main
