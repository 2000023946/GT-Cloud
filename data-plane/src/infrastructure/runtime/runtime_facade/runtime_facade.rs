
use crate::{
    domain::job::Job,
    infrastructure::runtime::{
        cleanup::cleanup_runtime::CleanupRuntime,
        configure_runtime::configure_runtime::ConfigureRuntime,
        states::runtime_state::RuntimeState,
        start_runtime::start_runtime::StartRuntime,
        stop_runtime::stop_runtime::StopRuntime,
    },
    ports::{
        i_process_spawner::IProcessSpawner,
        i_stop_runtime_os_adapter::StopRuntimeOsAdapter,
        i_working_directory_manager::IWorkingDirectoryManager,
        runtime::{Runtime, RuntimeError},
    },
};

pub struct RuntimeFacade<
    W: IWorkingDirectoryManager,
    P: IProcessSpawner,
    O: StopRuntimeOsAdapter,
> {
    runtime_state: RuntimeState,
    configure_runtime: ConfigureRuntime<W>,
    start_runtime: StartRuntime<P>,
    stop_runtime: StopRuntime<O>,
    cleanup: CleanupRuntime,
}

impl<
    W: IWorkingDirectoryManager,
    P: IProcessSpawner,
    O: StopRuntimeOsAdapter,
> RuntimeFacade<W, P, O> {
    pub fn new(
        working_directory_manager: W,
        process_spawner: P,
        stop_runtime_os_adapter: O,
    ) -> Self {
        Self {
            runtime_state: RuntimeState::new(),
            configure_runtime: ConfigureRuntime::new(working_directory_manager),
            start_runtime: StartRuntime::new(process_spawner),
            stop_runtime: StopRuntime::new(stop_runtime_os_adapter),
            cleanup: CleanupRuntime::new(),
        }
    }

    #[cfg(test)]
    pub(crate) fn runtime_state(&self) -> &RuntimeState {
        &self.runtime_state
    }
}

impl<
    W: IWorkingDirectoryManager,
    P: IProcessSpawner,
    O: StopRuntimeOsAdapter,
> Runtime for RuntimeFacade<W, P, O> {
    fn configure(&self, job: &Job) -> Result<(), RuntimeError> {
        self.configure_runtime
            .configure(&self.runtime_state, job)
            .map_err(RuntimeError::Configure)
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

    fn start(&self, job: &Job) -> Result<(), RuntimeError> {
        self.start_runtime
            .start(&self.runtime_state, job)
            .map_err(RuntimeError::Start)
    }

    fn stop(&self, job_id: String) -> Result<(), RuntimeError> {
        self.stop_runtime
            .stop(&self.runtime_state, job_id)
            .map_err(RuntimeError::Stop)
    }

    fn cleanup(&self, job_id: String) -> Result<(), String> {
        self.cleanup
            .cleanup(&self.runtime_state, job_id)
    }

    fn get_jobs(&self) -> Result<Vec<String>, String> {
        self.runtime_state.get_all_process()
    }
    
    fn delete_all_jobs(&self) -> Result<(), String> {
        for pid in self.runtime_state.get_all_process()? {
            let _ = self.stop(pid.clone());
            let _ = self.cleanup(pid);
        }
        self.runtime_state
            .delete_all_processes();
        Ok(())
    }
}
