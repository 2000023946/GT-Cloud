
use crate::{
    domain::child_process::child_process::ChildProcess,
    infrastructure::runtime::states::process_state::ProcessState,
    ports::i_process_spawner::{
        IProcessSpawner,
        ProcessSpawnerError,
    },
};

pub struct MockProcessSpawner {
    pub fail_create_child_process: bool,
    pub fail_create_stack: bool,
    pub fail_create_process: bool,
}

impl MockProcessSpawner {
    pub fn new() -> Self {
        Self {
            fail_create_child_process: false,
            fail_create_stack: false,
            fail_create_process: false,
        }
    }
}

impl IProcessSpawner for MockProcessSpawner {
    fn create_child_process(&self, process_state: ProcessState) -> ChildProcess {
        assert!(
            !self.fail_create_child_process,
            "Mock create_child_process failed"
        );

        ChildProcess {
            program: process_state.program,
            args: process_state.args,
            working_directory: process_state.working_directory,
            environment: process_state.environment,
        }
    }

    fn create_stack(&self) -> Result<Vec<u8>, ProcessSpawnerError> {
        if self.fail_create_stack {
            return Err(ProcessSpawnerError::StackAllocationFailed);
        }

        Ok(vec![0u8; 1024 * 1024])
    }

    fn create_process(
        &self,
        _stack: &mut Vec<u8>,
        _context: ChildProcess,
    ) -> Result<u32, ProcessSpawnerError> {
        if self.fail_create_process {
            return Err(ProcessSpawnerError::ProcessCreationFailed(
                "Mock process creation failed".to_string(),
            ));
        }

        Ok(1234)
    }
}
