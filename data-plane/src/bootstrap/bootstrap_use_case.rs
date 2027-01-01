use std::sync::Arc;

use crate::{applications::{clean::clean_use_case::CleanUseCase, get_job_logs::get_job_logs_use_case::GetJobLogsUseCase, get_job_resources::get_job_resources_use_case::GetJobResourcesUseCase, get_jobs::get_jobs_use_case::GetJobsUseCase, start_job::start_job_use_case::StartJobUseCase, stop_job::stop_job_use_case::StopJobUseCase}, ports::{i_code_repository::ICodeRepository, i_logs_reader::ILogsReader, i_resource_reader::IResourceReader, i_working_directory_manager::IWorkingDirectoryManager, resource_manager::ResourceManager, runtime::Runtime}};

pub struct BootstrapUseCase<
    RM: ResourceManager, 
    R: Runtime, 
    C: ICodeRepository, 
    L: ILogsReader,
    RR: IResourceReader,
    W: IWorkingDirectoryManager
> 
{
    pub start_job_use_case: StartJobUseCase<RM, R, C>,
    pub stop_job_use_case: StopJobUseCase<R, RM, C, W>,
    pub get_jobs_use_case: GetJobsUseCase<R>,
    pub get_job_logs_use_case: GetJobLogsUseCase<L, W>,
    pub get_job_resources_use_case: GetJobResourcesUseCase<RR>,
    pub clean_use_case: CleanUseCase<C, RM, R>,
}

impl<
    RM: ResourceManager, 
    R: Runtime, 
    C: ICodeRepository, 
    L: ILogsReader, 
    RR: IResourceReader,
    W: IWorkingDirectoryManager
>  BootstrapUseCase<RM, R, C, L, RR, W> {
    pub fn new(
        resource_manager: Arc<RM>, 
        runtime_manager: Arc<R>,
        code_repository: Arc<C>,
        logs_reader: Arc<L>,
        directory_manager: Arc<W>,
        resource_reader: Arc<RR>
    ) -> Self {
        let start_job_use_case = StartJobUseCase::new(
            Arc::clone(&resource_manager), 
            Arc::clone(&runtime_manager), 
            Arc::clone(&code_repository)
        );
        let stop_job_use_case = StopJobUseCase{
            runtime_manager: Arc::clone(&runtime_manager), 
            resource_manager: Arc::clone(&resource_manager), 
            code_repo: Arc::clone(&code_repository), 
            directory_manager: Arc::clone(&directory_manager)
        };
        let get_jobs_use_case = GetJobsUseCase{
            runtime: Arc::clone(&runtime_manager)
        };
        let get_job_logs_use_case = GetJobLogsUseCase{
            directory_manager: Arc::clone(&directory_manager), 
            logs_reader: Arc::clone(&logs_reader)
        };
        let get_job_resources_use_case = GetJobResourcesUseCase{
            resource_reader: Arc::clone(&resource_reader)
        };
        let clean_use_case = CleanUseCase::new(
            Arc::clone(&code_repository),
            Arc::clone(&resource_manager),
            Arc::clone(&runtime_manager)
        );
        Self {
            start_job_use_case, 
            stop_job_use_case, 
            get_job_logs_use_case, 
            get_job_resources_use_case, 
            get_jobs_use_case,
            clean_use_case
        }
    }
}