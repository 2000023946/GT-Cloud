use crate::{applications::stop_job::{stop_job_request::StopJobRequest, stop_job_response::StopJobResponse}, infrastructure::runtime::helpers::working_directory_manager::WorkingDirectoryManager, ports::{i_code_repository::ICodeRepository, resource_manager::ResourceManager, runtime::Runtime}};

pub struct StopJobUseCase<R: Runtime, RM: ResourceManager, C:ICodeRepository> {
    pub runtime_manager: R,
    pub resource_manager: RM,
    pub code_repo: C,
    pub directory_manager: WorkingDirectoryManager
}

impl<R: Runtime, RM: ResourceManager, C:ICodeRepository> StopJobUseCase<R, RM, C> {
    pub fn execute(&self, request: StopJobRequest) -> StopJobResponse {
        match self.runtime_manager.stop(request.job_id.clone()) {
            Ok(_) => {},
            Err(err) => {
                return StopJobResponse::error(err.to_string());
            }
        };
        match self.runtime_manager.cleanup(request.job_id.clone(

        )) {
            Ok(_) => {},
            Err(err) => {
                return StopJobResponse::error(err.to_string());
            }
        };

        match self.resource_manager.stop(request.job_id.clone()) {
            Ok(_) => {},
            Err(err) => {
                return StopJobResponse::error(err.to_string());
            }
        };

        match self.resource_manager.cleanup(request.job_id.clone()) {
            Ok(_) => {},
            Err(err) => {
                return StopJobResponse::error(err.to_string());
            }
        };
        // delete the code now when the job is gone
        let path = self.directory_manager.get_directory(&request.job_id.clone());
        match self.code_repo.delete(path) {
            Ok(_) => {},
            Err(err) => {
                return StopJobResponse::error(err.to_string());
            }
        };
        return StopJobResponse::success();
    }
}