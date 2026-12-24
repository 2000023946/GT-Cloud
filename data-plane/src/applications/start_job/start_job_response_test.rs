
#[cfg(test)]
mod tests {
    use crate::applications::start_job::start_job_response::{StartJobError, StartJobResponse};

    #[test]
    fn create_job_creation_error() {
        let response = StartJobResponse::create_error(
            StartJobError::JobCreationFailed("Invalid job".to_string()),
        );

        assert!(response.is_error);
        assert_eq!(response.message, "Job creation failed: Invalid job");
        assert!(response.error.is_some());
    }

    #[test]
    fn create_code_repository_error() {
        let response = StartJobResponse::create_error(
            StartJobError::CodeRepositoryFailed("File creation failed".to_string()),
        );

        assert!(response.is_error);
        assert_eq!(
            response.message,
            "Code repository failed: File creation failed"
        );
    }

    #[test]
    fn create_resource_configuration_error() {
        let response = StartJobResponse::create_error(
            StartJobError::ResourceConfigurationFailed("Configuration failed".to_string()),
        );

        assert!(response.is_error);
        assert_eq!(
            response.message,
            "Resource configuration failed: Configuration failed"
        );
    }

    #[test]
    fn create_runtime_configuration_error() {
        let response = StartJobResponse::create_error(
            StartJobError::RuntimeConfigurationFailed("Configuration failed".to_string()),
        );

        assert!(response.is_error);
        assert_eq!(
            response.message,
            "Runtime configuration failed: Configuration failed"
        );
    }

    #[test]
    fn create_runtime_start_error() {
        let response = StartJobResponse::create_error(
            StartJobError::RuntimeStartFailed("Process failed to start".to_string()),
        );

        assert!(response.is_error);
        assert_eq!(
            response.message,
            "Runtime start failed: Process failed to start"
        );
    }

    #[test]
    fn create_get_pid_error() {
        let response = StartJobResponse::create_error(
            StartJobError::GetPidFailed("PID unavailable".to_string()),
        );

        assert!(response.is_error);
        assert_eq!(
            response.message,
            "Getting process ID failed: PID unavailable"
        );
    }

    #[test]
    fn create_resource_start_error() {
        let response = StartJobResponse::create_error(
            StartJobError::ResourceStartFailed("Resource startup failed".to_string()),
        );

        assert!(response.is_error);
        assert_eq!(
            response.message,
            "Resource start failed: Resource startup failed"
        );
    }

    #[test]
    fn create_success_response() {
        let response = StartJobResponse::create_success(
            "Job successfully started!".to_string(),
        );

        assert!(!response.is_error);
        assert_eq!(response.message, "Job successfully started!");
        assert!(response.error.is_none());
    }

    #[test]
    fn error_response_serializes_correctly() {
        let response = StartJobResponse::create_error(
            StartJobError::RuntimeStartFailed("Process failed".to_string()),
        );

        let serialized = serde_json::to_string(&response).unwrap();

        assert!(serialized.contains("\"is_error\":true"));
        assert!(serialized.contains("\"RuntimeStartFailed\""));
        assert!(serialized.contains("\"Process failed\""));
    }

    #[test]
    fn success_response_serializes_correctly() {
        let response = StartJobResponse::create_success(
            "Job successfully started!".to_string(),
        );

        let serialized = serde_json::to_string(&response).unwrap();

        assert!(serialized.contains("\"is_error\":false"));
        assert!(serialized.contains("\"error\":null"));
    }

    #[test]
    fn error_response_deserializes_correctly() {
        let response = StartJobResponse::create_error(
            StartJobError::ResourceStartFailed("Startup failed".to_string()),
        );

        let serialized = serde_json::to_string(&response).unwrap();

        let deserialized: StartJobResponse =
            serde_json::from_str(&serialized).unwrap();

        assert!(deserialized.is_error);
        assert_eq!(deserialized.message, "Resource start failed: Startup failed");
        assert!(deserialized.error.is_some());
    }
}
