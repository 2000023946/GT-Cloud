use std::sync::Mutex;

use crate::{
    domain::job::Job,
    infrastructure::resource_manager::{
        cleanup_resources::cleanup_resources::CleanupResources,
        configure_resources::configure_resources::ConfigureResources,
        helpers::resource_path_manager::ResourcePathManager,
        start_resources::{
            cgroup_os_adapter::LinuxCgroupOsAdapter,
            start_resources::StartResources,
        },
        states::resource_manager_state::ResourceManagerState,
        stop_resources::stop_resources::StopResources,
    },
    ports::resource_manager::ResourceManager,
};

pub struct ResourceManagerFacade {
    state: Mutex<ResourceManagerState>,
    configure: ConfigureResources,
    start: StartResources<LinuxCgroupOsAdapter>,
    stop: StopResources<LinuxCgroupOsAdapter>,
    cleanup: CleanupResources<LinuxCgroupOsAdapter>,
}

impl ResourceManagerFacade {
    pub fn new(resource_root: String) -> Self {
        Self {
            state: Mutex::new(ResourceManagerState::default()),
            configure: ConfigureResources {
                resource_path_manager: ResourcePathManager { root: resource_root },
            },
            start: StartResources { os_adapter: LinuxCgroupOsAdapter },
            stop: StopResources { os_adapter: LinuxCgroupOsAdapter },
            cleanup: CleanupResources { os_adapter: LinuxCgroupOsAdapter },
        }
    }
}

impl ResourceManager for ResourceManagerFacade {
    fn configure(&self, job: &Job) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|e| format!("state lock poisoned: {}", e))?;
        self.configure.configure(&mut state, job)
    }

    fn start(&self, job: &Job, pid: u32) -> Result<(), String> {
        let state = self.state.lock().map_err(|e| format!("state lock poisoned: {}", e))?;
        self.start.start(&state, job, pid)
    }

    fn stop(&self, job_id: String) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|e| format!("state lock poisoned: {}", e))?;
        self.stop.stop(&mut state, job_id)
    }

    fn cleanup(&self, job_id: String) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|e| format!("state lock poisoned: {}", e))?;
        self.cleanup.cleanup(&mut state, job_id)
    }
}
