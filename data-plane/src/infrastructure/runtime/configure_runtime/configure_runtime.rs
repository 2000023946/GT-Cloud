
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
        println!("\n========== CONFIGURE RUNTIME ==========");

        let job_id = job.id.clone();

        println!("[ConfigureRuntime] Job ID: {}", job_id);
        println!("[ConfigureRuntime] Job name: {}", job.name);
        println!(
            "[ConfigureRuntime] App ID: {}",
            job.app.id
        );

        println!(
            "[ConfigureRuntime] Original command: {}",
            job.app.command
        );

        let mut command_parts = job.app.command.split_whitespace();

        let program = command_parts.next().unwrap_or_default().to_string();

        let args: Vec<String> = command_parts.map(String::from).collect();

        println!("[ConfigureRuntime] Program: {}", program);
        println!("[ConfigureRuntime] Arguments: {:?}", args);

        println!(
            "[ConfigureRuntime] Creating working directory for job: {}",
            job_id
        );

        let working_directory = self
            .working_directory_manager
            .create_directory(&job_id)
            .map_err(ConfigureRuntimeError::WorkingDirectoryCreationFailed)?;

        println!(
            "[ConfigureRuntime] Working directory created: {}",
            working_directory
        );

        let process_state = ProcessState {
            program,
            args,
            working_directory: Some(working_directory.clone()),
            environment: job.app.environment.clone(),
            pid: None,
        };

        println!(
            "[ConfigureRuntime] ProcessState working directory: {:?}",
            process_state.working_directory
        );

        println!(
            "[ConfigureRuntime] Environment variables count: {}",
            process_state.environment.len()
        );

        state.add_process(job_id.clone(), process_state);

        println!(
            "[ConfigureRuntime] ProcessState stored for job ID: {}",
            job_id
        );

        println!("========== CONFIGURE RUNTIME COMPLETE ==========\n");

        Ok(())
    }
}
