
use serde::{Deserialize, Serialize};

use crate::{
    domain::job::Job,
    infrastructure::runtime::states::{
        process_state::ProcessState,
        runtime_state::RuntimeState,
    },
    ports::i_working_directory_manager::{
        IWorkingDirectoryManager,
        WorkingDirectoryError,
    },
};

#[derive(Debug, Serialize, Deserialize)]
pub enum ConfigureRuntimeError {
    WorkingDirectoryCreationFailed(WorkingDirectoryError),
}

pub struct ConfigureRuntime<W: IWorkingDirectoryManager> {
    pub(crate) working_directory_manager: W,
}

impl<W: IWorkingDirectoryManager> ConfigureRuntime<W> {
    pub fn new(working_directory_manager: W) -> Self {
        Self {
            working_directory_manager,
        }
    }

    pub fn configure(
        &self,
        state: &RuntimeState,
        job: &Job,
    ) -> Result<(), ConfigureRuntimeError> {
        let job_id = job.id.clone();

        let mut command_parts = job.app.command.split_whitespace();

        let program = command_parts.next().unwrap_or_default().to_string();

        let args = command_parts.map(String::from).collect();

        let working_directory = self
            .working_directory_manager
            .create_directory(&job_id)
            .map_err(ConfigureRuntimeError::WorkingDirectoryCreationFailed)?;

        let process_state = ProcessState {
            program,
            args,
            working_directory: Some(working_directory),
            environment: job.app.environment.clone(),
            pid: None,
        };

        state.add_process(job_id, process_state);

        Ok(())
    }
}
