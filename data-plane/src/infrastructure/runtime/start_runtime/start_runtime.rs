
use crate::{
    domain::job::Job,
    infrastructure::runtime::states::runtime_state::RuntimeState,
    ports::i_process_spawner::{
        IProcessSpawner,
        ProcessSpawnerError,
    },
};

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum StartRuntimeError {
    ProcessStateNotFound,
    StackOperationFailed(ProcessSpawnerError),
    StackAccessFailed(String),
    ProcessCreationFailed(ProcessSpawnerError),
    ProcessIdUpdateFailed(String),
}

pub struct StartRuntime<P: IProcessSpawner> {
    process_spawner: P,
}

impl<P: IProcessSpawner> StartRuntime<P> {
    pub fn new(process_spawner: P) -> Self {
        Self { process_spawner }
    }

    pub fn start(
        &self,
        state: &RuntimeState,
        job: &Job,
    ) -> Result<(), StartRuntimeError> {
        let job_id = job.id.clone();

        let process_state = state
            .get_process(&job_id)
            .ok_or(StartRuntimeError::ProcessStateNotFound)?;

        let context = self.process_spawner.create_child_process(process_state);

        let mut stack = self.process_spawner
            .create_stack()
            .map_err(StartRuntimeError::StackOperationFailed)?;

        state.add_stack(job_id.clone(), stack);

        let child_pid = state
            .with_stack(&job_id, |stack| {
                self.process_spawner.create_process(stack, context)
            })
            .map_err(|error| {
                StartRuntimeError::StackAccessFailed(error.to_string())
            })?
            .map_err(StartRuntimeError::ProcessCreationFailed)?;

        state
            .set_pid(&job_id, child_pid)
            .map_err(|error| {
                StartRuntimeError::ProcessIdUpdateFailed(error.to_string())
            })?;

        Ok(())
    }
}
