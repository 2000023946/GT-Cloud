
#[cfg(test)]
mod tests {
    use crate::applications::stop_job::stop_job_response::{StopJobError, StopJobResponse};

use super::*;

    #[test]
    fn create_error_runtime_stop_failed() {
        let response = StopJobResponse::create_error(
            StopJobError::RuntimeStopFailed("Runtime error".to_string()),
        );

        assert!(response.is_error);
        assert_eq!(response.message, "Runtime stop failed: Runtime error");

        assert!(matches!(
            response.error,
            Some(StopJobError::RuntimeStopFailed(message))
                if message == "Runtime error"
        ));
    }

    #[test]
    fn create_error_runtime_cleanup_failed() {
        let response = StopJobResponse::create_error(
            StopJobError::RuntimeCleanupFailed("Cleanup error".to_string()),
        );

        assert!(response.is_error);
        assert_eq!(
            response.message,
            "Runtime cleanup failed: Cleanup error"
        );

        assert!(matches!(
            response.error,
            Some(StopJobError::RuntimeCleanupFailed(message))
                if message == "Cleanup error"
        ));
    }

    #[test]
    fn create_error_resource_stop_failed() {
        let response = StopJobResponse::create_error(
            StopJobError::ResourceStopFailed("Resource error".to_string()),
        );

        assert!(response.is_error);
        assert_eq!(
            response.message,
            "Resource stop failed: Resource error"
        );

        assert!(matches!(
            response.error,
            Some(StopJobError::ResourceStopFailed(message))
                if message == "Resource error"
        ));
    }

    #[test]
    fn create_error_code_deletion_failed() {
        let response = StopJobResponse::create_error(
            StopJobError::CodeDeletionFailed("Deletion error".to_string()),
        );

        assert!(response.is_error);
        assert_eq!(
            response.message,
            "Code deletion failed: Deletion error"
        );

        assert!(matches!(
            response.error,
            Some(StopJobError::CodeDeletionFailed(message))
                if message == "Deletion error"
        ));
    }

    #[test]
    fn create_success_returns_success_response() {
        let response = StopJobResponse::create_success(
            "Job successfully stopped!".to_string(),
        );

        assert!(!response.is_error);
        assert_eq!(response.message, "Job successfully stopped!");
        assert!(response.error.is_none());
    }

    #[test]
    fn create_error_preserves_empty_error_message() {
        let response = StopJobResponse::create_error(
            StopJobError::RuntimeStopFailed(String::new()),
        );

        assert!(response.is_error);
        assert_eq!(response.message, "Runtime stop failed: ");

        assert!(matches!(
            response.error,
            Some(StopJobError::RuntimeStopFailed(message))
                if message.is_empty()
        ));
    }

    #[test]
    fn create_success_preserves_empty_message() {
        let response =
            StopJobResponse::create_success(String::new());

        assert!(!response.is_error);
        assert!(response.message.is_empty());
        assert!(response.error.is_none());
    }
}
