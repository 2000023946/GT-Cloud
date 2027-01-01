
use std::sync::Mutex;

use crate::{
    domain::job::Job,
    infrastructure::{
        cgroups_os_adapter::linux_cgroups_os_adapter::LinuxCgroupOsAdapter,
        resource_manager::{
            configure_resources::configure_resources::ConfigureResources,
            initialize_cgroups::initialize_cgroups::InitializeCgroups,
            start_resources::start_resources::StartResources,
            states::resource_manager_state::ResourceManagerState,
            stop_resources::stop_resources::StopResources,
        },
        resource_path_manager::resource_path_manager::ResourcePathManager,
    },
    ports::{
        i_cgroups_os_adapter::CgroupOsAdapter,
        i_file_system::IFileSystem,
        i_resource_path_manager::IResourcePathManager,
        resource_manager::{ResourceManager, ResourceManagerError},
    },
};

pub struct ResourceManagerFacade<O: CgroupOsAdapter, P: IResourcePathManager> {
    state: Mutex<ResourceManagerState>,
    configure: ConfigureResources<P>,
    start: StartResources<O>,
    stop: StopResources<O>,

}

impl<F: IFileSystem + Clone>
    ResourceManagerFacade<LinuxCgroupOsAdapter<F>, ResourcePathManager>
{
    pub fn new(
        resource_root: String,
        file_system: F,
    ) -> Result<Self, ResourceManagerError> {
        let adapter = LinuxCgroupOsAdapter::new(file_system);

        Self::with_adapter(resource_root, adapter)
    }
}

impl<O: CgroupOsAdapter + Clone>
    ResourceManagerFacade<O, ResourcePathManager>
{
    pub fn with_adapter(
        resource_root: String,
        adapter: O,
    ) -> Result<Self, ResourceManagerError> {
        let initializer = InitializeCgroups {
            os_adapter: adapter.clone(),
        };

        initializer
            .initialize()
            .map_err(ResourceManagerError::InitializeFailed)?;

        Ok(Self {
            state: Mutex::new(ResourceManagerState::default()),

            configure: ConfigureResources {
                resource_path_manager: ResourcePathManager {
                    root: resource_root,
                },
            },

            start: StartResources {
                os_adapter: adapter.clone(),
            },

            stop: StopResources {
                os_adapter: adapter,
            },
        })
    }
}

impl<O: CgroupOsAdapter> ResourceManager for ResourceManagerFacade<O, ResourcePathManager> {
    fn configure(&self, job: &Job) -> Result<(), ResourceManagerError> {
        let mut state = self
            .state
            .lock()
            .map_err(|e| ResourceManagerError::StateLockPoisoned(e.to_string()))?;

        self.configure.configure(&mut state, job);

        Ok(())
    }

    fn start(&self, job: &Job, pid: u32) -> Result<(), ResourceManagerError> {
        let state = self
            .state
            .lock()
            .map_err(|e| ResourceManagerError::StateLockPoisoned(e.to_string()))?;

        self.start
            .start(&state, job, pid)
            .map_err(ResourceManagerError::StartFailed)
    }

    fn stop(&self, job_id: String) -> Result<(), ResourceManagerError> {
        let mut state = self
            .state
            .lock()
            .map_err(|e| ResourceManagerError::StateLockPoisoned(e.to_string()))?;

        self.stop
            .stop(&mut state, job_id)
            .map_err(ResourceManagerError::StopFailed)
    }
    
    fn delete_all_jobs(&self) -> Result<(), ResourceManagerError> {
        self.state
            .lock()
            .map_err(|e| ResourceManagerError::StateLockPoisoned(e.to_string()))?
            .allocations
            .clear();
        self.start.os_adapter
            .remove_all_cgroups();

        Ok(())
    }
}
