use std::sync::Arc;

use crate::{infrastructure::{
    cgroups_os_adapter::linux_cgroups_os_adapter::LinuxCgroupOsAdapter,
    code_repository::code_repository::CodeRepository,
    file_system::real_file_system::RealFileSystem,
    logs_reader::logs_reader::LogsReader,
    process_spawner::linux_process_spawner::LinuxProcessSpawner,
    resource_manager::resource_manager_facade::ResourceManagerFacade,
    resource_path_manager::resource_path_manager::ResourcePathManager,
    resource_reader::resource_reader::ResourceReader,
    runtime::runtime_facade::runtime_facade::RuntimeFacade,
    stop_runtime_adapter::linux_stop_runtime_adapter::LinuxStopRuntimeOsAdapter,
    working_directory_manager::working_directory_manager::WorkingDirectoryManager,
}, ports::i_working_directory_manager::IWorkingDirectoryManager};

pub struct BootstrapInfrastructure {
    pub runtime: Arc<
        RuntimeFacade<
            WorkingDirectoryManager<RealFileSystem>,
            LinuxProcessSpawner,
            LinuxStopRuntimeOsAdapter,
        >,
    >,

    pub resource_manager: Arc<
        ResourceManagerFacade<
            LinuxCgroupOsAdapter<RealFileSystem>,
            ResourcePathManager,
        >,
    >,

    pub code_repository: Arc<CodeRepository<RealFileSystem>>,
    pub logs_reader: Arc<LogsReader<RealFileSystem>>,
    pub working_directory_manager: Arc<WorkingDirectoryManager<RealFileSystem>>,
    pub resource_reader: Arc<ResourceReader<RealFileSystem>>,
}

impl BootstrapInfrastructure {
    pub fn new() -> Self {
        let file_system = RealFileSystem::new();

        let working_directory_manager = Arc::new(
            WorkingDirectoryManager::new(RealFileSystem::new()),
        );

        let runtime = Arc::new(RuntimeFacade::new(
            WorkingDirectoryManager::new(RealFileSystem::new()),
            LinuxProcessSpawner::new(),
            LinuxStopRuntimeOsAdapter::new(),
        ));

        let resource_manager = Arc::new(
            ResourceManagerFacade::new(
                working_directory_manager.get_resource_root(),
                RealFileSystem::new(),
            )
            .expect("Failed to initialize resource manager"),
        );

        let code_repository = Arc::new(
            CodeRepository::new(RealFileSystem::new()),
        );

        let logs_reader = Arc::new(LogsReader {
            file_system: RealFileSystem::new(),
        });

        let resource_reader = Arc::new(ResourceReader {
            file_system,
        });

        Self {
            runtime,
            resource_manager,
            code_repository,
            logs_reader,
            working_directory_manager,
            resource_reader,
        }
    }

    pub fn runtime(
        &self,
    ) -> Arc<
        RuntimeFacade<
            WorkingDirectoryManager<RealFileSystem>,
            LinuxProcessSpawner,
            LinuxStopRuntimeOsAdapter,
        >,
    > {
        Arc::clone(&self.runtime)
    }

    pub fn resource_manager(
        &self,
    ) -> Arc<
        ResourceManagerFacade<
            LinuxCgroupOsAdapter<RealFileSystem>,
            ResourcePathManager,
        >,
    > {
        Arc::clone(&self.resource_manager)
    }

    pub fn code_repository(&self) -> Arc<CodeRepository<RealFileSystem>> {
        Arc::clone(&self.code_repository)
    }

    pub fn logs_reader(&self) -> Arc<LogsReader<RealFileSystem>> {
        Arc::clone(&self.logs_reader)
    }

    pub fn working_directory_manager(
        &self,
    ) -> Arc<WorkingDirectoryManager<RealFileSystem>> {
        Arc::clone(&self.working_directory_manager)
    }

    pub fn resource_reader(&self) -> Arc<ResourceReader<RealFileSystem>> {
        Arc::clone(&self.resource_reader)
    }
}