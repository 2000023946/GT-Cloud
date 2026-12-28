#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{
        applications::get_job_resources::{
            get_job_resources_request::GetJobResourcesRequest, get_job_resources_response::GetJobResourcesError, get_job_resources_use_case::GetJobResourcesUseCase,
        }, infrastructure::resource_reader::mock_resource_reader::MockResourceReader,
    };

    fn create_request(job_id: &str) -> GetJobResourcesRequest {
        GetJobResourcesRequest {
            job_id: job_id.to_string(),
        }
    }

    #[test]
    fn execute_succeeds_when_resources_are_retrieved() {
        let reader = Arc::new(MockResourceReader {
            cpu_usage: 45.5,
            memory_usage: 1024.0,
            ..MockResourceReader::new()
        });

        let use_case = GetJobResourcesUseCase::new(Arc::clone(&reader));

        let response = use_case.execute(create_request("job-1"));

        assert!(!response.is_error);
        assert_eq!(response.cpu_usage, 45.5);
        assert_eq!(response.memory_usage, 1024.0);
        assert!(response.error.is_none());
    }

    #[test]
    fn execute_fails_when_cpu_retrieval_fails() {
        let reader = Arc::new(MockResourceReader {
            fail_read_cpu: true,
            ..MockResourceReader::new()
        });

        let use_case = GetJobResourcesUseCase::new(Arc::clone(&reader));

        let response = use_case.execute(create_request("job-1"));

        assert!(response.is_error);
        assert_eq!(response.cpu_usage, 0.0);
        assert_eq!(response.memory_usage, 0.0);

        assert!(matches!(
            response.error,
            Some(GetJobResourcesError::CpuRetrievalFailed(message))
                if message.contains("Mock CPU read failure")
        ));
    }

    #[test]
    fn execute_fails_when_memory_retrieval_fails() {
        let reader = Arc::new(MockResourceReader {
            cpu_usage: 45.5,
            fail_read_memory: true,
            ..MockResourceReader::new()
        });

        let use_case = GetJobResourcesUseCase::new(Arc::clone(&reader));

        let response = use_case.execute(create_request("job-1"));

        assert!(response.is_error);
        assert_eq!(response.cpu_usage, 0.0);
        assert_eq!(response.memory_usage, 0.0);

        assert!(matches!(
            response.error,
            Some(GetJobResourcesError::MemoryRetrievalFailed(message))
                if message.contains("Mock memory read failure")
        ));
    }

    #[test]
    fn execute_succeeds_with_zero_resource_usage() {
        let reader = Arc::new(MockResourceReader::new());

        let use_case = GetJobResourcesUseCase::new(Arc::clone(&reader));

        let response = use_case.execute(create_request("job-1"));

        assert!(!response.is_error);
        assert_eq!(response.cpu_usage, 0.0);
        assert_eq!(response.memory_usage, 0.0);
        assert!(response.error.is_none());
    }
}