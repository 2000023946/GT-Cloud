
#[cfg(test)]
mod tests {
    use crate::applications::get_job_resources::get_job_resources_response::{GetJobResourcesError, GetJobResourcesResponse};

use super::*;

    #[test]
    fn create_success_returns_resource_usage() {
        let response = GetJobResourcesResponse::create_success(45.5, 1024.0);

        assert!(!response.is_error);
        assert_eq!(response.cpu_usage, 45.5);
        assert_eq!(response.memory_usage, 1024.0);
        assert_eq!(
            response.message,
            "Job resources successfully retrieved!"
        );
        assert!(response.error.is_none());
    }

    #[test]
    fn create_success_with_zero_usage() {
        let response = GetJobResourcesResponse::create_success(0.0, 0.0);

        assert!(!response.is_error);
        assert_eq!(response.cpu_usage, 0.0);
        assert_eq!(response.memory_usage, 0.0);
        assert!(response.error.is_none());
    }

    #[test]
    fn create_error_for_cpu_retrieval_failure() {
        let response = GetJobResourcesResponse::create_error(
            GetJobResourcesError::CpuRetrievalFailed(
                "CPU file unavailable".to_string(),
            ),
        );

        assert!(response.is_error);
        assert_eq!(response.cpu_usage, 0.0);
        assert_eq!(response.memory_usage, 0.0);
        assert_eq!(
            response.message,
            "CPU usage retrieval failed: CPU file unavailable"
        );

        assert!(matches!(
            response.error,
            Some(GetJobResourcesError::CpuRetrievalFailed(message))
                if message == "CPU file unavailable"
        ));
    }

    #[test]
    fn create_error_for_memory_retrieval_failure() {
        let response = GetJobResourcesResponse::create_error(
            GetJobResourcesError::MemoryRetrievalFailed(
                "Memory file unavailable".to_string(),
            ),
        );

        assert!(response.is_error);
        assert_eq!(response.cpu_usage, 0.0);
        assert_eq!(response.memory_usage, 0.0);
        assert_eq!(
            response.message,
            "Memory usage retrieval failed: Memory file unavailable"
        );

        assert!(matches!(
            response.error,
            Some(GetJobResourcesError::MemoryRetrievalFailed(message))
                if message == "Memory file unavailable"
        ));
    }
}
