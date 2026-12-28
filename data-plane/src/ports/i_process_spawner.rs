
use crate::{
    domain::child_process::child_process::ChildProcess, infrastructure::runtime::states::process_state::ProcessState,
};

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum ProcessSpawnerError {
    StackAllocationFailed,
    ProcessCreationFailed(String),
}

pub trait IProcessSpawner {
    fn create_child_process(&self, process_state: ProcessState) -> ChildProcess;

    fn create_stack(&self) -> Result<Vec<u8>, ProcessSpawnerError>;

    fn create_process(
        &self,
        stack: &mut Vec<u8>,
        context: ChildProcess,
    ) -> Result<u32, ProcessSpawnerError>;
}
