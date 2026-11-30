
use crate::{
    domain::job::Job,
    infrastructure::runtime::{
        helpers::working_directory_manager::WorkingDirectoryManager,
        states::{
            process_state::ProcessState,
            runtime_state::RuntimeState,
        },
    },
};

pub struct ConfigureRuntime {
    pub(crate) working_directory_manager: WorkingDirectoryManager,
}

impl ConfigureRuntime {
    pub fn new(
        working_directory_manager: WorkingDirectoryManager,
    ) -> Self {
        Self {
            working_directory_manager,
        }
    }

    pub fn configure(
        &self,
        state: &RuntimeState,
        job: &Job,
    ) -> Result<(), String> {
        let job_id = job.id.clone();

        let mut command_parts =
            job.app.command.split_whitespace();

        let program = match command_parts.next() {
            Some(program) => program.to_string(),

            None => {
                return Err(
                    "Command cannot be empty".to_string()
                );
            }
        };

        let args =
            command_parts
                .map(String::from)
                .collect();

        let working_directory = self
            .working_directory_manager
            .create_directory(&job_id)
            .map_err(|error| {
                format!(
                    "Failed to create working directory for job {}: {}",
                    job_id,
                    error
                )
            })?;

        let process_state = ProcessState {
            program,
            args,
            working_directory: Some(working_directory),
            environment: job.app.environment.clone(),
            pid: None,
        };

        state.add_process(
            job_id,
            process_state,
        );

        Ok(())
    }
}
