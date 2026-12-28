use std::sync::Arc;

use crate::{
    applications::get_job_logs::{
        get_job_logs_request::GetJobLogsRequest,
        get_job_logs_response::{
            GetJobLogsError,
            GetJobLogsResponse,
        },
    },
    ports::{
        i_logs_reader::ILogsReader,
        i_working_directory_manager::IWorkingDirectoryManager,
    },
};

pub struct GetJobLogsUseCase<R: ILogsReader, W: IWorkingDirectoryManager> {
    pub directory_manager: Arc<W>,
    pub logs_reader: Arc<R>,
}

impl<R: ILogsReader, W: IWorkingDirectoryManager> GetJobLogsUseCase<R, W> {
    pub fn new(
        directory_manager: Arc<W>,
        logs_reader: Arc<R>,
    ) -> Self {
        Self {
            directory_manager,
            logs_reader,
        }
    }

    pub fn execute(&self, request: GetJobLogsRequest) -> GetJobLogsResponse {
        let directory = match self.directory_manager.create_directory(&request.job_id) {
            Ok(directory) => directory,
            Err(error) => {
                return GetJobLogsResponse::create_error(
                    GetJobLogsError::DirectoryCreationFailed(format!("{error:?}")),
                );
            }
        };

        let stderr = match self.logs_reader.read_stderr(directory.clone()) {
            Ok(stderr) => stderr,
            Err(error) => {
                return GetJobLogsResponse::create_error(
                    GetJobLogsError::StderrRetrievalFailed(format!("{error:?}")),
                );
            }
        };

        let stdout = match self.logs_reader.read_stdout(directory) {
            Ok(stdout) => stdout,
            Err(error) => {
                return GetJobLogsResponse::create_error(
                    GetJobLogsError::StdoutRetrievalFailed(format!("{error:?}")),
                );
            }
        };

        GetJobLogsResponse::create_success(stdout, stderr)
    }
}