use std::sync::Arc;

use crate::{
    applications::get_job_logs::{
        get_job_logs_request::GetJobLogsRequest,
        get_job_logs_response::GetJobLogsResponse,
    },
    infrastructure::runtime::helpers::working_directory_manager::WorkingDirectoryManager,
    ports::i_logs_reader::ILogsReader,
};

pub struct GetJobLogsUseCase<R: ILogsReader> {
    pub directory_manager: Arc<WorkingDirectoryManager>,
    pub logs_reader: Arc<R>,
}

impl<R: ILogsReader> GetJobLogsUseCase<R> {
    pub fn new(
        directory_manager: Arc<WorkingDirectoryManager>,
        logs_reader: Arc<R>,
    ) -> Self {
        Self {
            directory_manager,
            logs_reader,
        }
    }

    pub fn execute(&self, request: GetJobLogsRequest) -> GetJobLogsResponse {
        let directory = match self.directory_manager.create_directory(&request.job_id) {
            Ok(dir) => dir,
            Err(err) => return GetJobLogsResponse::error(err.to_string()),
        };

        let std_err = match self.logs_reader.read_stderr(directory.clone()) {
            Ok(std_err) => std_err,
            Err(err) => return GetJobLogsResponse::error(err.to_string()),
        };

        let std_out = match self.logs_reader.read_stdout(directory) {
            Ok(std_out) => std_out,
            Err(err) => return GetJobLogsResponse::error(err.to_string()),
        };

        GetJobLogsResponse::success(std_out, std_err)
    }
}