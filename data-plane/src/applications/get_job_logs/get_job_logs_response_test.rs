#[cfg(test)]
mod tests {
    use crate::applications::get_job_logs::get_job_logs_response::{GetJobLogsError, GetJobLogsResponse};

use super::*;

    #[test]
    fn create_success_returns_logs() {
        let response = GetJobLogsResponse::create_success(
            "stdout contents".to_string(),
            "stderr contents".to_string(),
        );

        assert!(!response.is_error);
        assert_eq!(response.stdout, "stdout contents");
        assert_eq!(response.stderr, "stderr contents");
        assert_eq!(response.message, "Job logs successfully retrieved!");
        assert!(response.error.is_none());
    }

    #[test]
    fn create_success_with_empty_logs() {
        let response =
            GetJobLogsResponse::create_success(String::new(), String::new());

        assert!(!response.is_error);
        assert!(response.stdout.is_empty());
        assert!(response.stderr.is_empty());
        assert!(response.error.is_none());
    }

    #[test]
    fn create_error_for_directory_creation_failure() {
        let response = GetJobLogsResponse::create_error(
            GetJobLogsError::DirectoryCreationFailed(
                "Directory unavailable".to_string(),
            ),
        );

        assert!(response.is_error);
        assert!(response.stdout.is_empty());
        assert!(response.stderr.is_empty());
        assert_eq!(
            response.message,
            "Working directory creation failed: Directory unavailable"
        );

        assert!(matches!(
            response.error,
            Some(GetJobLogsError::DirectoryCreationFailed(message))
                if message == "Directory unavailable"
        ));
    }

    #[test]
    fn create_error_for_stderr_retrieval_failure() {
        let response = GetJobLogsResponse::create_error(
            GetJobLogsError::StderrRetrievalFailed(
                "Stderr unavailable".to_string(),
            ),
        );

        assert!(response.is_error);
        assert!(response.stdout.is_empty());
        assert!(response.stderr.is_empty());
        assert_eq!(
            response.message,
            "Stderr retrieval failed: Stderr unavailable"
        );

        assert!(matches!(
            response.error,
            Some(GetJobLogsError::StderrRetrievalFailed(message))
                if message == "Stderr unavailable"
        ));
    }

    #[test]
    fn create_error_for_stdout_retrieval_failure() {
        let response = GetJobLogsResponse::create_error(
            GetJobLogsError::StdoutRetrievalFailed(
                "Stdout unavailable".to_string(),
            ),
        );

        assert!(response.is_error);
        assert!(response.stdout.is_empty());
        assert!(response.stderr.is_empty());
        assert_eq!(
            response.message,
            "Stdout retrieval failed: Stdout unavailable"
        );

        assert!(matches!(
            response.error,
            Some(GetJobLogsError::StdoutRetrievalFailed(message))
                if message == "Stdout unavailable"
        ));
    }
}