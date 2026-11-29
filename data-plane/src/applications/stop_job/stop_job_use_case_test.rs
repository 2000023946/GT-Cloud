
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        applications::stop_job::{
            stop_job_request::StopJobRequest,
            stop_job_use_case::StopJobUseCase,
        }, domain::{
            job::Job,
            resource_states::resource_states::ResourceStates,
            runtime_states::runtime_states::RuntimeStates,
        }, infrastructure::runtime::helpers::working_directory_manager::WorkingDirectoryManager, ports::{
            i_code_repository::ICodeRepository,
            resource_manager::ResourceManager,
            runtime::Runtime,
        },
    };
    use std::sync::Mutex;

    struct MockRuntime {
        stop_error: Option<String>,
        cleanup_error: Option<String>,
        calls: Mutex<Vec<String>>,
    }

    impl MockRuntime {
        fn new(stop_error: Option<String>, cleanup_error: Option<String>) -> Self {
            Self {
                stop_error,
                cleanup_error,
                calls: Mutex::new(Vec::new()),
            }
        }
    }

    impl Runtime for MockRuntime {
        fn configure(&self, _job: &Job) -> Result<(), String> {
            unreachable!("configure should not be called")
        }

        fn get_pid(&self, _job: &Job) -> Result<u32, String> {
            unreachable!("get_pid should not be called")
        }

        fn start(&self, _job: &Job) -> Result<(), String> {
            unreachable!("start should not be called")
        }

        fn stop(&self, job_id: String) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("stop:{job_id}"));

            match &self.stop_error {
                Some(error) => Err(error.clone()),
                None => Ok(()),
            }
        }

        fn cleanup(&self, job_id: String) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("cleanup:{job_id}"));

            match &self.cleanup_error {
                Some(error) => Err(error.clone()),
                None => Ok(()),
            }
        }
        
        fn get_jobs(&self) -> Result<Vec<String>, String> {
            todo!()
        }
    }

    struct MockResourceManager {
        stop_error: Option<String>,
        cleanup_error: Option<String>,
        calls: Mutex<Vec<String>>,
    }

    impl MockResourceManager {
        fn new(stop_error: Option<String>, cleanup_error: Option<String>) -> Self {
            Self {
                stop_error,
                cleanup_error,
                calls: Mutex::new(Vec::new()),
            }
        }
    }

    impl ResourceManager for MockResourceManager {
        fn configure(&self, _job: &Job) -> Result<(), String> {
            unreachable!("configure should not be called")
        }

        fn start(&self, _job: &Job, _pid: u32) -> Result<(), String> {
            unreachable!("start should not be called")
        }

        fn monitor(&self, _job_id: String) -> Result<ResourceStates, String> {
            unreachable!("monitor should not be called")
        }

        fn stop(&self, job_id: String) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("stop:{job_id}"));

            match &self.stop_error {
                Some(error) => Err(error.clone()),
                None => Ok(()),
            }
        }

        fn cleanup(&self, job_id: String) -> Result<(), String> {
            self.calls.lock().unwrap().push(format!("cleanup:{job_id}"));

            match &self.cleanup_error {
                Some(error) => Err(error.clone()),
                None => Ok(()),
            }
        }
    }

    struct MockCodeRepository {
        delete_error: Option<String>,
        calls: Mutex<Vec<String>>,
    }

    impl MockCodeRepository {
        fn new(delete_error: Option<String>) -> Self {
            Self {
                delete_error,
                calls: Mutex::new(Vec::new()),
            }
        }
    }

    impl ICodeRepository for MockCodeRepository {
        fn create(&self, _code: Vec<u8>, _path: String) -> Result<(), String> {
            unreachable!("create should not be called")
        }

        fn delete(&self, path: String) -> Result<(), String> {
            self.calls.lock().unwrap().push(path);

            match &self.delete_error {
                Some(error) => Err(error.clone()),
                None => Ok(()),
            }
        }
    }

    fn create_use_case(
        runtime_stop_error: Option<String>,
        runtime_cleanup_error: Option<String>,
        resource_stop_error: Option<String>,
        resource_cleanup_error: Option<String>,
        code_delete_error: Option<String>,
    ) -> StopJobUseCase<MockRuntime, MockResourceManager, MockCodeRepository> {
        StopJobUseCase {
            runtime_manager: MockRuntime::new(
                runtime_stop_error,
                runtime_cleanup_error,
            ),
            resource_manager: MockResourceManager::new(
                resource_stop_error,
                resource_cleanup_error,
            ),
            code_repo: MockCodeRepository::new(code_delete_error),
            directory_manager: WorkingDirectoryManager::new(),
        }
    }

    fn request() -> StopJobRequest {
        StopJobRequest {
            job_id: "job-123".to_string(),
        }
    }

    #[test]
    fn test_stop_job_success() {
        let use_case = create_use_case(None, None, None, None, None);

        let response = use_case.execute(request());

        assert!(response.is_success);
        assert!(!response.is_error);

        assert_eq!(
            *use_case.runtime_manager.calls.lock().unwrap(),
            vec!["stop:job-123", "cleanup:job-123"]
        );

        assert_eq!(
            *use_case.resource_manager.calls.lock().unwrap(),
            vec!["stop:job-123", "cleanup:job-123"]
        );

        assert_eq!(
            *use_case.code_repo.calls.lock().unwrap(),
            vec!["/tmp/working_directory/job-123"]
        );
    }

    #[test]
    fn test_stop_job_stops_after_failure() {
        let cases = [
            (
                "runtime stop",
                Some("runtime stop failed".to_string()),
                None,
                None,
                None,
                None,
                vec!["stop:job-123"],
                vec![],
                vec![],
            ),
            (
                "runtime cleanup",
                None,
                Some("runtime cleanup failed".to_string()),
                None,
                None,
                None,
                vec!["stop:job-123", "cleanup:job-123"],
                vec![],
                vec![],
            ),
            (
                "resource stop",
                None,
                None,
                Some("resource stop failed".to_string()),
                None,
                None,
                vec!["stop:job-123", "cleanup:job-123"],
                vec!["stop:job-123"],
                vec![],
            ),
            (
                "resource cleanup",
                None,
                None,
                None,
                Some("resource cleanup failed".to_string()),
                None,
                vec!["stop:job-123", "cleanup:job-123"],
                vec!["stop:job-123", "cleanup:job-123"],
                vec![],
            ),
            (
                "code deletion",
                None,
                None,
                None,
                None,
                Some("code deletion failed".to_string()),
                vec!["stop:job-123", "cleanup:job-123"],
                vec!["stop:job-123", "cleanup:job-123"],
                vec!["/tmp/working_directory/job-123"],
            ),
        ];

        for (
            name,
            runtime_stop_error,
            runtime_cleanup_error,
            resource_stop_error,
            resource_cleanup_error,
            code_delete_error,
            expected_runtime_calls,
            expected_resource_calls,
            expected_code_calls,
        ) in cases
        {
            let use_case = create_use_case(
                runtime_stop_error,
                runtime_cleanup_error,
                resource_stop_error,
                resource_cleanup_error,
                code_delete_error,
            );

            let response = use_case.execute(request());

            assert!(response.is_error, "{name}: expected error response");
            assert!(!response.is_success, "{name}: expected unsuccessful response");

            assert_eq!(
                *use_case.runtime_manager.calls.lock().unwrap(),
                expected_runtime_calls,
                "{name}: unexpected runtime calls"
            );

            assert_eq!(
                *use_case.resource_manager.calls.lock().unwrap(),
                expected_resource_calls,
                "{name}: unexpected resource manager calls"
            );

            assert_eq!(
                *use_case.code_repo.calls.lock().unwrap(),
                expected_code_calls,
                "{name}: unexpected code repository calls"
            );
        }
    }
}
