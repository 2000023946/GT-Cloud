
use std::{fs::File, sync::Arc};

use crate::infrastructure::{
        code_repository::code_repository::CodeRepository, file_reader::file_reader::FileReader, logs_reader::logs_reader::LogsReader, resource_manager::{
            resource_manager_facade::ResourceManagerFacade,
            start_resources::cgroup_os_adapter::LinuxCgroupOsAdapter,
        }, resource_reader::resource_reader::ResourceReader, runtime::{
            helpers::working_directory_manager::WorkingDirectoryManager,
            runtime_facade::runtime_facade::RuntimeFacade,
        },
    };

pub struct BootstrapInfrastructure {
    runtime: Arc<RuntimeFacade>,
    resource_manager: Arc<ResourceManagerFacade<LinuxCgroupOsAdapter>>,
    code_repository: Arc<CodeRepository>,
    logs_reader: Arc<LogsReader<FileReader>>,
    working_directory_manager: Arc<WorkingDirectoryManager>,
    resource_reader: Arc<ResourceReader<FileReader>>
}

impl BootstrapInfrastructure {
    pub fn new() -> Self {
        let runtime = Arc::new(RuntimeFacade::new());

        let file_reader = FileReader {};
        let code_repository = Arc::new(CodeRepository::new());
        let logs_reader = Arc::new(LogsReader { file_reader });

        let working_directory_manager =
            Arc::new(WorkingDirectoryManager::new());

        let resource_manager = Arc::new(
            ResourceManagerFacade::new(
                working_directory_manager.get_resource_root(),
            ),
        );

        let resource_reader = Arc::new(
            ResourceReader { file_reader: FileReader {  } }
        );

        Self {
            runtime,
            resource_manager,
            code_repository,
            logs_reader,
            working_directory_manager,
            resource_reader
        }
    }

    pub fn runtime(&self) -> Arc<RuntimeFacade> {
        Arc::clone(&self.runtime)
    }

    pub fn resource_manager(
        &self,
    ) -> Arc<ResourceManagerFacade<LinuxCgroupOsAdapter>> {
        Arc::clone(&self.resource_manager)
    }

    pub fn code_repository(&self) -> Arc<CodeRepository> {
        Arc::clone(&self.code_repository)
    }

    pub fn logs_reader(&self) -> Arc<LogsReader<FileReader>> {
        Arc::clone(&self.logs_reader)
    }

    pub fn working_directory_manager(&self) -> Arc<WorkingDirectoryManager> {
        Arc::clone(&self.working_directory_manager)
    }
    pub fn resource_reader(&self) -> Arc<ResourceReader<FileReader>> {
        Arc::clone(&self.resource_reader)
    }
}
