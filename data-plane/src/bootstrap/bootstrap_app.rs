
use std::fs::File;

use crate::bootstrap::{
    bootstrap_infratructure::BootstrapInfrastructure,
    bootstrap_use_case::BootstrapUseCase,
};
use crate::infrastructure::resource_reader::resource_reader::ResourceReader;
use crate::infrastructure::{
    code_repository::code_repository::CodeRepository,
    file_reader::file_reader::FileReader,
    logs_reader::logs_reader::LogsReader,
    resource_manager::{
        resource_manager_facade::ResourceManagerFacade,
        start_resources::cgroup_os_adapter::LinuxCgroupOsAdapter,
    },
    runtime::runtime_facade::runtime_facade::RuntimeFacade,
};

pub struct BootstrapApp {
    infrastructure: BootstrapInfrastructure,
    use_cases: BootstrapUseCase<
        ResourceManagerFacade<LinuxCgroupOsAdapter>,
        RuntimeFacade,
        CodeRepository,
        LogsReader<FileReader>,
        ResourceReader<FileReader>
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
            infrastructure.resource_reader()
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
        ResourceManagerFacade<LinuxCgroupOsAdapter>,
        RuntimeFacade,
        CodeRepository,
        LogsReader<FileReader>,
        ResourceReader<FileReader>
    > {
        &self.use_cases
    }
}
