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
        println!("\n========== START JOB ==========");
        println!("[StartJobUseCase] Incoming request:");
        println!("  ID: {}", request.id);
        println!("  Name: {}", request.name);
        println!("  CPU: {}", request.cpu);
        println!("  Memory: {}", request.memory);
        println!("  Path: {}", request.path);
        println!("  Command: {}", request.command);
        println!("  File size: {} bytes", request.file.len());
        println!("  Environment: {:?}", request.environment);

        // 1. Create the job.
        println!("\n[StartJobUseCase] Step 1: Creating job.");

        let job = match Job::new(
            request.id.clone(),
            request.name,
            request.cpu,
            request.memory,
            request.path.clone(),
            request.command,
            request.environment,
        ) {
            Ok(job) => {
                println!("[StartJobUseCase] Job created successfully.");
                println!("  Job ID: {}", job.id);
                println!("  Job path: {}", job.app.code_path);
                println!("  Job command: {}", job.app.command);
                job
            }
            Err(error) => {
                println!("[StartJobUseCase] Job creation failed: {error:?}");

                return StartJobResponse::create_error(
                    StartJobError::JobCreationFailed(format!("{error:?}")),
                );
            }
        };

        // 2. Check for duplicate job IDs.
        println!("\n[StartJobUseCase] Step 2: Checking existing jobs.");

        match self.runtime_manager.get_jobs() {
            Ok(jobs) => {
                println!("[StartJobUseCase] Existing jobs: {:?}", jobs);

                if jobs.contains(&job.id) {
                    println!(
                        "[StartJobUseCase] Job ID {} already exists.",
                        job.id
                    );

                    return StartJobResponse::create_error(
                        StartJobError::JobCreationFailed(format!(
                            "Job {} already exists",
                            job.id
                        )),
                    );
                }
            }
            Err(error) => {
                println!(
                    "[StartJobUseCase] Could not retrieve existing jobs: {error:?}"
                );
            }
        }

        // 3. Save the code.
        println!("\n[StartJobUseCase] Step 3: Saving source code.");
        println!("  Repository input path: {}", job.app.code_path);
        println!("  Repository job ID: {}", job.id);
        println!("  Source file size: {} bytes", request.file.len());

        match self.code_repository.create(
            request.file,
            job.app.code_path.clone(),
            job.id.clone(),
        ) {
            Ok(()) => {
                println!("[StartJobUseCase] Source code saved successfully.");
            }
            Err(error) => {
                println!(
                    "[StartJobUseCase] Source code creation failed: {error:?}"
                );

                return StartJobResponse::create_error(
                    StartJobError::CodeRepositoryFailed(format!("{error:?}")),
                );
            }
        }

        // 4. Configure resources.
        println!("\n[StartJobUseCase] Step 4: Configuring resources.");

        if let Err(error) = self.resource_manager.configure(&job) {
            println!(
                "[StartJobUseCase] Resource configuration failed: {error:?}"
            );

            self.rollback(&job.id, RollbackStage::CodeSaved);

            return StartJobResponse::create_error(
                StartJobError::ResourceConfigurationFailed(format!("{error:?}")),
            );
        }

        println!("[StartJobUseCase] Resources configured successfully.");

        // 5. Configure the runtime.
        println!("\n[StartJobUseCase] Step 5: Configuring runtime.");
        println!("  Runtime job path: {}", job.app.code_path);
        println!("  Runtime command: {}", job.app.command);

        if let Err(error) = self.runtime_manager.configure(&job) {
            println!(
                "[StartJobUseCase] Runtime configuration failed: {error:?}"
            );

            self.rollback(&job.id, RollbackStage::ResourcesConfigured);

            return StartJobResponse::create_error(
                StartJobError::RuntimeConfigurationFailed(format!("{error:?}")),
            );
        }

        println!("[StartJobUseCase] Runtime configured successfully.");

        // 6. Start the runtime.
        println!("\n[StartJobUseCase] Step 6: Starting runtime.");

        if let Err(error) = self.runtime_manager.start(&job) {
            println!("[StartJobUseCase] Runtime start failed: {error:?}");

            self.rollback(&job.id, RollbackStage::RuntimeConfigured);

            return StartJobResponse::create_error(
                StartJobError::RuntimeStartFailed(format!("{error:?}")),
            );
        }

        println!("[StartJobUseCase] Runtime started successfully.");

        // 7. Retrieve the process ID.
        println!("\n[StartJobUseCase] Step 7: Retrieving process ID.");

        let pid = match self.runtime_manager.get_pid(&job) {
            Ok(pid) => {
                println!("[StartJobUseCase] Retrieved PID: {}", pid);
                pid
            }
            Err(error) => {
                println!(
                    "[StartJobUseCase] Failed to retrieve PID: {error:?}"
                );

                self.rollback(&job.id, RollbackStage::ProcessStarted);

                return StartJobResponse::create_error(
                    StartJobError::GetPidFailed(error),
                );
            }
        };

        // 8. Start resource management.
        println!("\n[StartJobUseCase] Step 8: Starting resource management.");
        println!("  Job ID: {}", job.id);
        println!("  PID: {}", pid);

        if let Err(error) = self.resource_manager.start(&job, pid) {
            println!(
                "[StartJobUseCase] Resource manager start failed: {error:?}"
            );

            self.rollback(&job.id, RollbackStage::ProcessStarted);

            return StartJobResponse::create_error(
                StartJobError::ResourceStartFailed(format!("{error:?}")),
            );
        }

        println!("[StartJobUseCase] Resource management started successfully.");
        println!("\n========== START JOB SUCCESS ==========\n");

        // 9. Return success.
        StartJobResponse::create_success(
            "Job successfully started!".to_owned(),
        )
    }

    /// Undoes the finished steps in reverse order.
    fn rollback(&self, job_id: &str, stage: RollbackStage) {
        println!("\n========== START JOB ROLLBACK ==========");
        println!("[StartJobUseCase] Rolling back job: {}", job_id);
        println!("[StartJobUseCase] Rollback stage: {:?}", stage);

        if stage >= RollbackStage::ProcessStarted {
            println!("[Rollback] Stopping runtime.");

            if let Err(error) =
                self.runtime_manager.stop(job_id.to_string())
            {
                println!(
                    "[Rollback] Runtime stop failed: {error:?}"
                );
            } else {
                println!("[Rollback] Runtime stopped.");
            }
        }

        if stage >= RollbackStage::RuntimeConfigured {
            println!("[Rollback] Cleaning up runtime.");

            if let Err(error) =
                self.runtime_manager.cleanup(job_id.to_string())
            {
                println!(
                    "[Rollback] Runtime cleanup failed: {error}"
                );
            } else {
                println!("[Rollback] Runtime cleaned up.");
            }
        }

        if stage >= RollbackStage::ResourcesConfigured {
            println!("[Rollback] Stopping resource management.");

            if let Err(error) =
                self.resource_manager.stop(job_id.to_string())
            {
                println!(
                    "[Rollback] Resource stop failed: {error:?}"
                );
            } else {
                println!("[Rollback] Resource management stopped.");
            }
        }

        let directory = format!(
            "{}/{}",
            WORKING_DIRECTORY_ROOT.trim_end_matches('/'),
            job_id
        );

        println!("[Rollback] Deleting code directory: {}", directory);

        if let Err(error) = self.code_repository.delete(directory) {
            println!(
                "[Rollback] Code deletion failed: {error:?}"
            );
        } else {
            println!("[Rollback] Code directory deleted.");
        }

        println!("========== ROLLBACK COMPLETE ==========\n");
    }
}