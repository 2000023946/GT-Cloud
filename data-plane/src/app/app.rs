use crate::{app::i_app::IApp, bootstrap::bootstrap_app::BootstrapApp, ports::{i_code_repository::ICodeRepository, resource_manager::ResourceManager, runtime::Runtime}};

pub struct App {
    pub bootstrap: BootstrapApp
}

impl App {
    pub fn new() -> Self {
        let bootstrap = BootstrapApp::new();
        Self { bootstrap }
    }
}

impl IApp for App {
    fn start_job(&self, request: crate::applications::start_job::start_job_request::StartJobRequest) -> crate::applications::start_job::start_job_response::StartJobResponse {
        self.bootstrap.use_cases().start_job_use_case.start_job(request)
    }

    fn stop_job(&self, request: crate::applications::stop_job::stop_job_request::StopJobRequest) -> crate::applications::stop_job::stop_job_response::StopJobResponse {
        self.bootstrap.use_cases().stop_job_use_case.execute(request)
    }

    fn get_jobs(&self) -> crate::applications::get_jobs::get_jobs_response::GetJobsResponse {
        self.bootstrap.use_cases().get_jobs_use_case.execute()
    }

    fn get_job_logs(&self, request: crate::applications::get_job_logs::get_job_logs_request::GetJobLogsRequest) -> crate::applications::get_job_logs::get_job_logs_response::GetJobLogsResponse {
        self.bootstrap.use_cases().get_job_logs_use_case.execute(request)
    }

    fn get_job_resources(
        &self,
        request: crate::applications::get_job_resources::get_job_resources_request::GetJobResourcesRequest,
    ) -> crate::applications::get_job_resources::get_job_resources_response::GetJobResourcesResponse {
        self.bootstrap.use_cases().get_job_resources_use_case.execute(request)
    }
    
    fn reset(&self) -> Result<(), String> {
        self.bootstrap.infrastructure().runtime.delete_all_jobs();
        self.bootstrap.infrastructure().resource_manager.delete_all_jobs();
        self.bootstrap.infrastructure().code_repository.delete_all();
        Ok(())
    }
    
}