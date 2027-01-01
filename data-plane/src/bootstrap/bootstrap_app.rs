use crate::bootstrap::{
    bootstrap_infratructure::BootstrapInfrastructure,
    bootstrap_use_case::BootstrapUseCase,
};

use crate::infrastructure::{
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
};

pub struct BootstrapApp {
    infrastructure: BootstrapInfrastructure,

    use_cases: BootstrapUseCase<
        ResourceManagerFacade<
            LinuxCgroupOsAdapter<RealFileSystem>,
            ResourcePathManager,
        >,
        RuntimeFacade<
            WorkingDirectoryManager<RealFileSystem>,
            LinuxProcessSpawner,
            LinuxStopRuntimeOsAdapter,
        >,
        CodeRepository<RealFileSystem>,
        LogsReader<RealFileSystem>,
        ResourceReader<RealFileSystem>,
        WorkingDirectoryManager<RealFileSystem>,
    >,
}

// Composition root
impl BootstrapApp {
    pub fn new() -> Self {
        let infrastructure = BootstrapInfrastructure::new();

        let use_cases = BootstrapUseCase::new(
            infrastructure.resource_manager(),
            infrastructure.runtime(),
            infrastructure.code_repository(),
            infrastructure.logs_reader(),
            infrastructure.working_directory_manager(),
            infrastructure.resource_reader(),
            
        );

        Self {
            infrastructure,
            use_cases,
        }
    }

    pub fn infrastructure(&self) -> &BootstrapInfrastructure {
        &self.infrastructure
    }

    pub fn use_cases(
        &self,
    ) -> &BootstrapUseCase<
        ResourceManagerFacade<
            LinuxCgroupOsAdapter<RealFileSystem>,
            ResourcePathManager,
        >,
        RuntimeFacade<
            WorkingDirectoryManager<RealFileSystem>,
            LinuxProcessSpawner,
            LinuxStopRuntimeOsAdapter,
        >,
        CodeRepository<RealFileSystem>,
        LogsReader<RealFileSystem>,
        ResourceReader<RealFileSystem>,
        WorkingDirectoryManager<RealFileSystem>,
    > {
        &self.use_cases
    }
}