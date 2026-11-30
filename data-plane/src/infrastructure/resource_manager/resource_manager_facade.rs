use crate::{
    domain::{job::Job, resource_states::resource_states::ResourceStates},
    infrastructure::resource_manager::{
        cleanup_resources::cleanup_resources::CleanupResources,
        configure_resources::configure_resources::ConfigureResources,
        helpers::resource_path_manager::ResourcePathManager,
        monitor_resources::{
            monitor_resources::MonitorResources,
            monitor_resources_os_adapter::LinuxResourceMonitorOsAdapter,
        },
        start_resources::start_resources::StartResources,
        states::resource_manager_state::ResourceManagerState,
    },
    ports::{logger::Logger, metrics::Metrics, resource_manager::ResourceManager},
};

pub struct ResourceManagerFacade<L, M>
where
    L: Logger,
    M: Metrics,
{
    state: ResourceManagerState,
    configure: ConfigureResources<L, M>,
    start: StartResources<L, M>,
    monitor: MonitorResources<L, M, LinuxResourceMonitorOsAdapter>,
    cleanup: CleanupResources<L, M>,
}

impl<L, M> ResourceManagerFacade<L, M>
where
    L: Logger + Clone,
    M: Metrics + Clone,
{
    pub fn new(logger: L, metrics: M) -> Self {
        Self {
            state: ResourceManagerState::new(),
            configure: ConfigureResources {
                resource_path_manager: ResourcePathManager {
                    root: "/var/lib/gt-cloud/resources".to_string(),
                },
                logger: logger.clone(),
                metrics: metrics.clone(),
            },
            start: StartResources {
                logger: logger.clone(),
                metrics: metrics.clone(),
            },
            monitor: MonitorResources {
                logger: logger.clone(),
                metrics: metrics.clone(),
                os_adapter: LinuxResourceMonitorOsAdapter,
            },
            cleanup: CleanupResources {
                logger,
                metrics,
            },
        }
    }

    #[cfg(test)]
    pub(crate) fn state(&self) -> &ResourceManagerState {
        &self.state
    }
}

impl<L, M> ResourceManager for ResourceManagerFacade<L, M>
where
    L: Logger + Clone,
    M: Metrics + Clone,
{
    fn configure(&self, job: Job) -> Result<(), String> {
        self.configure.configure(&self.state, job)
    }

    fn start(&self, job: &Job, pid: u32) -> Result<(), String> {
        self.start.start(&self.state, job, pid)
    }

    fn monitor(&self, job: &Job) -> Result<ResourceStates, String> {
        self.monitor.monitor(&self.state, job)
    }

    fn cleanup(&self, job: &Job) -> Result<(), String> {
        self.cleanup.cleanup(&self.state, job)
    }
}
