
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
            request.id,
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
        let file_name = std::path::Path::new(&request.path)
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| {
                StartJobResponse::create_error(
                    StartJobError::CodeRepositoryFailed(
                        "Invalid file path: unable to extract filename".to_string(),
                    ),
                )
            });

        let file_name = match file_name {
            Ok(name) => name,
            Err(response) => return response,
        };

        let code_path = format!(
            "{}/{}/{}",
            WORKING_DIRECTORY_ROOT.trim_end_matches('/'),
            job.id,
            file_name
        );

        println!("[StartJob] Job ID: {}", job.id);
        println!("[StartJob] Original request path: {}", request.path);
        println!("[StartJob] Extracted filename: {}", file_name);
        println!("[StartJob] Destination path: {}", code_path);

        if let Err(error) = self
            .code_repository
            .create(request.file, code_path)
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
