use std::sync::Mutex;

use crate::{
    domain::{job::Job, resource_states::resource_states::ResourceStates},
    infrastructure::resource_manager::{
        cleanup_resources::cleanup_resources::CleanupResources,
        configure_resources::configure_resources::ConfigureResources,
        helpers::resource_path_manager::ResourcePathManager,
        start_resources::start_resources::StartResources,
        states::resource_manager_state::ResourceManagerState,
        stop_resources::stop_resources::StopResources,
    },
    ports::resource_manager::ResourceManager,
};

pub struct ResourceManagerFacade {
    state: Mutex<ResourceManagerState>,
    configure: ConfigureResources,
    start: StartResources,
    stop: StopResources,
    cleanup: CleanupResources,
}

impl ResourceManagerFacade {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(ResourceManagerState::default()),
            configure: ConfigureResources {
                resource_path_manager: ResourcePathManager {
                    root: "/var/lib/gt-cloud/resources".to_string(),
                },
            },
            start: StartResources,
            stop: StopResources,
            cleanup: CleanupResources,
        }
    }
}

impl ResourceManager for ResourceManagerFacade {
    fn configure(&self, job: &Job) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        self.configure.configure(&mut state, job)
    }

    fn start(&self, job: &Job, pid: u32) -> Result<(), String> {
        let state = self.state.lock().unwrap();
        self.start.start(&state, job, pid)
    }

    fn monitor(&self, _job_id: String) -> Result<ResourceStates, String> {
        Err("monitor not yet implemented".to_string())
    }

    fn stop(&self, job_id: String) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        self.stop.stop(&mut state, job_id)
    }

    fn cleanup(&self, job_id: String) -> Result<(), String> {
        let mut state = self.state.lock().unwrap();
        self.cleanup.cleanup(&mut state, job_id)
    }
}
