use crate::{infrastructure::runtime::helpers::working_directory_manager::WorkingDirectoryManager, ports::{i_code_repository::ICodeRepository, i_logs_reader::ILogsReader, resource_manager::ResourceManager, runtime::Runtime}};

pub trait IBootstrap<R, RM, C, L>
where
    R: Runtime,
    RM: ResourceManager,
    C: ICodeRepository,
    L: ILogsReader,
{
    fn runtime(&self) -> &R;
    fn resource_manager(&self) -> &RM;
    fn code_repository(&self) -> &C;
    fn logs_reader(&self) -> &L;
    fn working_directory_manager(&self) -> &WorkingDirectoryManager;
}
