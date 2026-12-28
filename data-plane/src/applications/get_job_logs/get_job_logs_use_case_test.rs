#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{
        applications::get_job_logs::{
            get_job_logs_request::GetJobLogsRequest, get_job_logs_response::GetJobLogsError, get_job_logs_use_case::GetJobLogsUseCase,
        }, infrastructure::{
            logs_reader::mock_logs_reader::MockLogsReader,
            working_directory_manager::mock_working_directory_manager::MockWorkingDirectoryManager,
        },
    };

    fn create_request(job_id: &str) -> GetJobLogsRequest {
        GetJobLogsRequest {
            job_id: job_id.to_string(),
        }
    }

    #[test]
    fn execute_succeeds_when_logs_are_retrieved() {
        let directory_manager =
            Arc::new(MockWorkingDirectoryManager::new());

        let logs_reader = Arc::new(MockLogsReader {
            stdout_contents: "stdout contents".to_string(),
            stderr_contents: "stderr contents".to_string(),
            ..MockLogsReader::new()
        });

        let use_case = GetJobLogsUseCase::new(
            Arc::clone(&directory_manager),
            Arc::clone(&logs_reader),
        );

        let response = use_case.execute(create_request("job-1"));

        assert!(!response.is_error);
        assert_eq!(response.stdout, "stdout contents");
        assert_eq!(response.stderr, "stderr contents");
        assert!(response.error.is_none());
    }

    #[test]
    fn execute_succeeds_when_logs_are_empty() {
        let directory_manager =
            Arc::new(MockWorkingDirectoryManager::new());

        let logs_reader = Arc::new(MockLogsReader::new());

        let use_case = GetJobLogsUseCase::new(
            Arc::clone(&directory_manager),
            Arc::clone(&logs_reader),
        );

        let response = use_case.execute(create_request("job-1"));

        assert!(!response.is_error);
        assert!(response.stdout.is_empty());
        assert!(response.stderr.is_empty());
    }

    #[test]
    fn execute_fails_when_directory_creation_fails() {
        let directory_manager = Arc::new(MockWorkingDirectoryManager {
            fail_create_directory: true,
            ..MockWorkingDirectoryManager::new()
        });

        let logs_reader = Arc::new(MockLogsReader::new());

        let use_case = GetJobLogsUseCase::new(
            Arc::clone(&directory_manager),
            Arc::clone(&logs_reader),
        );

        let response = use_case.execute(create_request("job-1"));

        assert!(response.is_error);
        assert!(response.stdout.is_empty());
        assert!(response.stderr.is_empty());

        assert!(matches!(
            response.error,
            Some(GetJobLogsError::DirectoryCreationFailed(message))
                if message.contains("Mock directory creation failure")
        ));
    }

    #[test]
    fn execute_fails_when_stderr_retrieval_fails() {
        let directory_manager =
            Arc::new(MockWorkingDirectoryManager::new());

        let logs_reader = Arc::new(MockLogsReader {
            fail_read_stderr: true,
            ..MockLogsReader::new()
        });

        let use_case = GetJobLogsUseCase::new(
            Arc::clone(&directory_manager),
            Arc::clone(&logs_reader),
        );

        let response = use_case.execute(create_request("job-1"));

        assert!(response.is_error);
        assert!(response.stdout.is_empty());
        assert!(response.stderr.is_empty());

        assert!(matches!(
            response.error,
            Some(GetJobLogsError::StderrRetrievalFailed(message))
                if message.contains("Mock stderr read failure")
        ));
    }

    #[test]
    fn execute_fails_when_stdout_retrieval_fails() {
        let directory_manager =
            Arc::new(MockWorkingDirectoryManager::new());

        let logs_reader = Arc::new(MockLogsReader {
            fail_read_stdout: true,
            stderr_contents: "stderr contents".to_string(),
            ..MockLogsReader::new()
        });

        let use_case = GetJobLogsUseCase::new(
            Arc::clone(&directory_manager),
            Arc::clone(&logs_reader),
        );

        let response = use_case.execute(create_request("job-1"));

        assert!(response.is_error);
        assert!(response.stdout.is_empty());
        assert!(response.stderr.is_empty());

        assert!(matches!(
            response.error,
            Some(GetJobLogsError::StdoutRetrievalFailed(message))
                if message.contains("Mock stdout read failure")
        ));
    }
}