#[cfg(test)]
mod get_job_resources_use_case_test {
    use std::sync::Arc;

    use crate::{
        applications::get_job_resources::{
            get_job_resources_request::GetJobResourcesRequest,
            get_job_resources_use_case::GetJobResourcesUseCase,
        },
        ports::i_resource_reader::IResourceReader,
    };

    struct MockResourceReader {
        cpu_result: Result<f64, String>,
        memory_result: Result<f64, String>,
        cpu_path: std::sync::Mutex<Option<String>>,
        memory_path: std::sync::Mutex<Option<String>>,
    }

    impl MockResourceReader {
        fn new(
            cpu_result: Result<f64, String>,
            memory_result: Result<f64, String>,
        ) -> Self {
            Self {
                cpu_result,
                memory_result,
                cpu_path: std::sync::Mutex::new(None),
                memory_path: std::sync::Mutex::new(None),
            }
        }
    }

    impl IResourceReader for MockResourceReader {
        fn read_cpu(&self, path: String) -> Result<f64, String> {
            *self.cpu_path.lock().unwrap() = Some(path);
            self.cpu_result.clone()
        }

        fn read_memory(&self, path: String) -> Result<f64, String> {
            *self.memory_path.lock().unwrap() = Some(path);
            self.memory_result.clone()
        }
    }

    fn create_request(job_id: &str) -> GetJobResourcesRequest {
        GetJobResourcesRequest::new(job_id.to_string()).unwrap()
    }

    #[test]
    fn test_execute_success() {
        let resource_reader = Arc::new(MockResourceReader::new(
            Ok(45.5),
            Ok(1024.0),
        ));

        let use_case = GetJobResourcesUseCase::new(resource_reader.clone());

        let response = use_case.execute(create_request("test-job-1"));

        assert!(!response.is_error);
        assert_eq!(response.message, "");
        assert_eq!(response.cpu_usage, 45.5);
        assert_eq!(response.memory_usage, 1024.0);
    }

    #[test]
    fn test_execute_cpu_read_failure() {
        let resource_reader = Arc::new(MockResourceReader::new(
            Err("Failed to read CPU usage".to_string()),
            Ok(1024.0),
        ));

        let use_case = GetJobResourcesUseCase::new(resource_reader);

        let response = use_case.execute(create_request("test-job-1"));

        assert!(response.is_error);
        assert_eq!(response.message, "Failed to read CPU usage");
        assert_eq!(response.cpu_usage, 0.0);
        assert_eq!(response.memory_usage, 0.0);
    }

    #[test]
    fn test_execute_memory_read_failure() {
        let resource_reader = Arc::new(MockResourceReader::new(
            Ok(45.5),
            Err("Failed to read memory usage".to_string()),
        ));

        let use_case = GetJobResourcesUseCase::new(resource_reader);

        let response = use_case.execute(create_request("test-job-1"));

        assert!(response.is_error);
        assert_eq!(response.message, "Failed to read memory usage");
        assert_eq!(response.cpu_usage, 0.0);
        assert_eq!(response.memory_usage, 0.0);
    }

    #[test]
    fn test_execute_uses_correct_resource_paths() {
        let resource_reader = Arc::new(MockResourceReader::new(
            Ok(45.5),
            Ok(1024.0),
        ));

        let use_case = GetJobResourcesUseCase::new(resource_reader.clone());

        use_case.execute(create_request("test-job-1"));

        assert_eq!(
            *resource_reader.cpu_path.lock().unwrap(),
            Some("/sys/fs/cgroup/gt-cloud/test-job-1".to_string())
        );

        assert_eq!(
            *resource_reader.memory_path.lock().unwrap(),
            Some("/sys/fs/cgroup/gt-cloud/test-job-1".to_string())
        );
    }
}