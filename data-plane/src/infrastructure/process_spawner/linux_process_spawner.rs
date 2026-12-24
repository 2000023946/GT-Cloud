
use crate::{
    domain::child_process::child_process::ChildProcess,
    infrastructure::runtime::states::process_state::ProcessState,
    ports::i_process_spawner::{
        IProcessSpawner,
        ProcessSpawnerError,
    },
};

#[cfg(target_os = "linux")]
use crate::infrastructure::process_spawner::helpers::{
    create_child_process::create_child_process,
    create_child_stack::create_child_stack,
    create_process::create_process,
};

pub struct LinuxProcessSpawner;

impl LinuxProcessSpawner {
    pub fn new() -> Self {
        Self
    }
}

impl IProcessSpawner for LinuxProcessSpawner {
    fn create_child_process(&self, process_state: ProcessState) -> ChildProcess {
        #[cfg(target_os = "linux")]
        {
            create_child_process(process_state)
        }

        #[cfg(not(target_os = "linux"))]
        {
            let _ = process_state;
            unimplemented!("Child process creation is only supported on Linux")
        }
    }

    fn create_stack(&self) -> Result<Vec<u8>, ProcessSpawnerError> {
        #[cfg(target_os = "linux")]
        {
            Ok(create_child_stack())
        }

        #[cfg(not(target_os = "linux"))]
        {
            Err(ProcessSpawnerError::ProcessCreationFailed(
                "Stack allocation is only supported on Linux".to_string(),
            ))
        }
    }

    fn create_process(
        &self,
        stack: &mut Vec<u8>,
        context: ChildProcess,
    ) -> Result<u32, ProcessSpawnerError> {
        #[cfg(target_os = "linux")]
        {
            create_process(stack, context)
                .map_err(ProcessSpawnerError::ProcessCreationFailed)
        }

        #[cfg(not(target_os = "linux"))]
        {
            let _ = stack;
            let _ = context;

            Err(ProcessSpawnerError::ProcessCreationFailed(
                "Process creation is only supported on Linux".to_string(),
            ))
        }
    }
}
