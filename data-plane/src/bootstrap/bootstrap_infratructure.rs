use crate::{bootstrap::i_bootstrap::IBootstrap, domain::resource::Resource, infrastructure::{code_repository::{self, code_repository::CodeRepository}, file_reader::file_reader::FileReader, logs_reader::logs_reader::LogsReader, resource_manager::{resource_manager_facade::ResourceManagerFacade, start_resources::cgroup_os_adapter::LinuxCgroupOsAdapter}, runtime::{helpers::working_directory_manager::WorkingDirectoryManager, runtime_facade::runtime_facade::RuntimeFacade}}, ports::{i_code_repository::ICodeRepository, i_logs_reader::ILogsReader, resource_manager::ResourceManager, runtime::Runtime}};

pub struct BootstrapInfrastructure {
    runtime: RuntimeFacade,
    resource_manager: ResourceManagerFacade<LinuxCgroupOsAdapter>,
    code_repository: CodeRepository,
    logs_reader: LogsReader<FileReader>,
    working_directory_manager: WorkingDirectoryManager,
}

impl BootstrapInfrastructure {
    pub fn new() -> Self {
        let runtime_facade = RuntimeFacade::new();
        let file_reader = FileReader{};
        let code_repository = CodeRepository::new();
        let logs_reader = LogsReader{file_reader};
        let working_directory_manager = WorkingDirectoryManager::new();
        let resource_manager = ResourceManagerFacade::new(
            working_directory_manager.get_resource_root()
        );
        Self {
            runtime: runtime_facade,
            resource_manager: resource_manager,
            code_repository: code_repository,
            logs_reader: logs_reader,
            working_directory_manager: working_directory_manager
        }
    }
}

impl IBootstrap<
    RuntimeFacade,
    ResourceManagerFacade<LinuxCgroupOsAdapter>,
    CodeRepository,
    LogsReader<FileReader>,
> for BootstrapInfrastructure {
    fn runtime(&self) -> &RuntimeFacade {
        &self.runtime
    }

    fn resource_manager(&self) -> &ResourceManagerFacade<LinuxCgroupOsAdapter> {
        &self.resource_manager
    }

    fn code_repository(&self) -> &CodeRepository {
        &self.code_repository
    }

    fn logs_reader(&self) -> &LogsReader<FileReader> {
        &self.logs_reader
    }

    fn working_directory_manager(&self) -> &WorkingDirectoryManager {
        &self.working_directory_manager
    }
}