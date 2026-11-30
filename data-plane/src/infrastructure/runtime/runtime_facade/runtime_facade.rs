use crate::{
    domain::{
        job::Job,
        runtime_states::runtime_states::RuntimeStates,
    },
    infrastructure::runtime::{
        cleanup::cleanup_runtime::CleanupRuntime,
        configure_runtime::configure_runtime::ConfigureRuntime,
        helpers::working_directory_manager::WorkingDirectoryManager,
        start_runtime::start_runtime::StartRuntime,
        states::runtime_state::RuntimeState,
        stop_runtime::{
            stop_runtime::StopRuntime,
            stop_runtime_os_adapter::LinuxStopRuntimeOsAdapter,
        },
    },
    ports::runtime::Runtime,
};

pub struct RuntimeFacade {
    runtime_state: RuntimeState,
    configure_runtime: ConfigureRuntime,
    start_runtime: StartRuntime,
    stop_runtime: StopRuntime<LinuxStopRuntimeOsAdapter>,
    cleanup: CleanupRuntime,
}

impl RuntimeFacade {
    pub fn new() -> Self {
        let state = RuntimeState::new();

        let working_directory_manager =
            WorkingDirectoryManager::new();

        let configure_runtime =
            ConfigureRuntime::new(working_directory_manager);

        let start_runtime =
            StartRuntime::new();

        let stop_runtime_os_adapter =
            LinuxStopRuntimeOsAdapter::new();

        let stop_runtime =
            StopRuntime::new(stop_runtime_os_adapter);


        let cleanup = CleanupRuntime::new();

        Self {
            runtime_state: state,
            configure_runtime,
            start_runtime,
            stop_runtime,
            cleanup,
        }
    }

    #[cfg(test)]
    pub(crate) fn runtime_state(&self) -> &RuntimeState {
        &self.runtime_state
    }
}

impl Runtime for RuntimeFacade {
    fn configure(&self, job: &Job) -> Result<(), String> {
        self.configure_runtime.configure(&self.runtime_state, job)
    }

    fn start(&self, job: &Job) -> Result<(), String> {
        self.start_runtime.start(&self.runtime_state, job)
    }


    fn stop(&self, job_id: String) -> Result<(), String> {
        self.stop_runtime.stop(&self.runtime_state, job_id)
    }

    fn cleanup(&self, job_id: String) -> Result<(), String> {
        self.cleanup.cleanup(&self.runtime_state, job_id)
    }

    fn get_pid(&self, job: &Job) -> Result<u32, String> {
        let process = self
            .runtime_state
            .get_process(&job.id)
            .ok_or_else(|| "Process does not exist!".to_string())?;

        process
            .pid
            .ok_or_else(|| "Pid does not exist!".to_string())
    }

    fn get_jobs(&self) -> Result<Vec<String>, String> {
        self.runtime_state.get_all_process()
    }
}