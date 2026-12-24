
#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{
        applications::stop_job::{
            stop_job_request::StopJobRequest,
            stop_job_response::StopJobError,
            stop_job_use_case::StopJobUseCase,
        },
        infrastructure::{
            code_repository::mock_code_repository::MockCodeRepository,
            resource_manager::mock::mock_resource_manager::MockResourceManager,
            runtime::{
                mock::mock_runtime::MockRuntime,
                stop_runtime::stop_runtime::StopRuntimeError,
            },
            working_directory_manager::mock_working_directory_manager::MockWorkingDirectoryManager,
        },
        ports::{
            resource_manager::ResourceManagerError,
            runtime::RuntimeError,
        },
    };

    fn create_request() -> StopJobRequest {
        StopJobRequest {
            job_id: "job-1".to_string(),
        }
    }

    fn create_use_case_with_mocks() -> (
        StopJobUseCase<
            MockRuntime,
            MockResourceManager,
            MockCodeRepository,
            MockWorkingDirectoryManager,
        >,
        Arc<MockRuntime>,
        Arc<MockResourceManager>,
        Arc<MockCodeRepository>,
    ) {
        let runtime = Arc::new(MockRuntime::new());
        let resource_manager = Arc::new(MockResourceManager::new());
        let code_repository = Arc::new(MockCodeRepository::new());
        let directory_manager =
            Arc::new(MockWorkingDirectoryManager::new());

        let use_case = StopJobUseCase::new(
            Arc::clone(&runtime),
            Arc::clone(&resource_manager),
            Arc::clone(&code_repository),
            directory_manager,
        );

        (
            use_case,
            runtime,
            resource_manager,
            code_repository,
        )
    }

    // SUCCESS

    #[test]
    fn execute_succeeds() {
        let (use_case, runtime, resource_manager, _) =
            create_use_case_with_mocks();

        let response = use_case.execute(create_request());

        assert!(!response.is_error);
        assert!(response.error.is_none());
        assert_eq!(response.message, "Job successfully stopped!");

        assert_eq!(*runtime.stop_calls.borrow(), 1);
        assert_eq!(*runtime.cleanup_calls.borrow(), 1);
        assert_eq!(*resource_manager.stop_calls.borrow(), 1);
    }

    // RUNTIME STOP

    #[test]
    fn execute_fails_when_job_does_not_exist() {
        let (use_case, runtime, resource_manager, _) =
            create_use_case_with_mocks();

        runtime.set_stop_results(vec![
            Err(RuntimeError::Stop(
                StopRuntimeError::ProcessNotFound("job-1".to_string()),
            )),
        ]);

        let response = use_case.execute(create_request());

        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StopJobError::JobNotFound(job_id))
                if job_id == "job-1"
        ));

        assert_eq!(*runtime.stop_calls.borrow(), 1);
        assert_eq!(*runtime.cleanup_calls.borrow(), 0);
        assert_eq!(*resource_manager.stop_calls.borrow(), 0);
    }

    #[test]
    fn execute_fails_when_runtime_has_system_error() {
        let (use_case, runtime, resource_manager, _) =
            create_use_case_with_mocks();

        runtime.set_stop_results(vec![
            Err(RuntimeError::Stop(
                StopRuntimeError::SignalFailed {
                    pid: 1234,
                    error: "Permission denied".to_string(),
                },
            )),
        ]);

        let response = use_case.execute(create_request());

        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StopJobError::RuntimeSystemError(_))
        ));

        assert_eq!(*runtime.stop_calls.borrow(), 1);
        assert_eq!(*runtime.cleanup_calls.borrow(), 0);
        assert_eq!(*resource_manager.stop_calls.borrow(), 0);
    }

    // RUNTIME CLEANUP

    #[test]
    fn execute_fails_when_runtime_cleanup_fails() {
        let (use_case, runtime, resource_manager, _) =
            create_use_case_with_mocks();

        runtime.set_cleanup_results(vec![
            Err("Runtime cleanup failed".to_string()),
        ]);

        let response = use_case.execute(create_request());

        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StopJobError::RuntimeCleanupFailed(message))
                if message == "Runtime cleanup failed"
        ));

        assert_eq!(*runtime.stop_calls.borrow(), 1);
        assert_eq!(*runtime.cleanup_calls.borrow(), 1);
        assert_eq!(*resource_manager.stop_calls.borrow(), 0);
    }

    // RESOURCE STOP

    #[test]
    fn execute_fails_when_resource_stop_fails() {
        let (use_case, runtime, resource_manager, _) =
            create_use_case_with_mocks();

        resource_manager.set_stop_results(vec![
            Err(ResourceManagerError::StateLockPoisoned(
                "Mock lock failure".to_string(),
            )),
        ]);

        let response = use_case.execute(create_request());

        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StopJobError::ResourceStopFailed(_))
        ));

        assert_eq!(*runtime.stop_calls.borrow(), 1);
        assert_eq!(*runtime.cleanup_calls.borrow(), 1);
        assert_eq!(*resource_manager.stop_calls.borrow(), 1);
    }

    // CODE DELETION

    #[test]
    fn execute_fails_when_code_deletion_fails() {
        let (use_case, runtime, resource_manager, _) =
            create_use_case_with_mocks();

        let mut failing_repository = MockCodeRepository::new();
        failing_repository.fail_delete = true;

        let use_case = StopJobUseCase::new(
            Arc::clone(&runtime),
            Arc::clone(&resource_manager),
            Arc::new(failing_repository),
            Arc::new(MockWorkingDirectoryManager::new()),
        );

        let response = use_case.execute(create_request());

        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StopJobError::CodeDeletionFailed(_))
        ));

        assert_eq!(*runtime.stop_calls.borrow(), 1);
        assert_eq!(*runtime.cleanup_calls.borrow(), 1);
        assert_eq!(*resource_manager.stop_calls.borrow(), 1);
    }
}