use std::sync::Arc;

use crate::{
    applications::start_job::{
        start_job_request::StartJobRequest,
        start_job_response::StartJobError,
        start_job_use_case::StartJobUseCase,
    },
    infrastructure::{
        code_repository::mock_code_repository::MockCodeRepository,
        resource_manager::mock::mock_resource_manager::MockResourceManager,
        runtime::{
            mock::mock_runtime::MockRuntime,
            start_runtime::start_runtime::StartRuntimeError,
        },
    },
    ports::{
        resource_manager::ResourceManagerError,
        runtime::RuntimeError,
    },
};

fn create_request() -> StartJobRequest {
    StartJobRequest {
        id: "job-1".to_string(),
        name: "Test Job".to_string(),
        cpu: 1.0,
        memory: 512.0,
        path: "/tmp/job-1".to_string(),
        file: vec![1, 2, 3],
        command: "echo hello".to_string(),
        environment: vec![],
    }
}

fn create_use_case_with_mocks() -> (
    StartJobUseCase<MockResourceManager, MockRuntime, MockCodeRepository>,
    Arc<MockResourceManager>,
    Arc<MockRuntime>,
    Arc<MockCodeRepository>,
) {
    let resource_manager = Arc::new(MockResourceManager::new());
    let runtime = Arc::new(MockRuntime::new());
    let code_repository = Arc::new(MockCodeRepository::new());

    let use_case = StartJobUseCase::new(
        Arc::clone(&resource_manager),
        Arc::clone(&runtime),
        Arc::clone(&code_repository),
    );

    (
        use_case,
        resource_manager,
        runtime,
        code_repository,
    )
}

// SUCCESS

#[test]
fn start_job_succeeds() {
    let (use_case, resource_manager, runtime, _) =
        create_use_case_with_mocks();

    let response = use_case.start_job(create_request());

    assert!(!response.is_error);
    assert_eq!(response.message, "Job successfully started!");
    assert!(response.error.is_none());

    assert_eq!(*resource_manager.configure_calls.borrow(), 1);
    assert_eq!(*resource_manager.start_calls.borrow(), 1);

    assert_eq!(*runtime.configure_calls.borrow(), 1);
    assert_eq!(*runtime.start_calls.borrow(), 1);
    assert_eq!(*runtime.get_pid_calls.borrow(), 1);
}

// JOB CREATION

#[test]
fn start_job_fails_when_job_creation_fails() {
    let (use_case, resource_manager, runtime, _) =
        create_use_case_with_mocks();

    let mut request = create_request();
    request.id = "".to_string();

    let response = use_case.start_job(request);

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(StartJobError::JobCreationFailed(_))
    ));

    assert_eq!(*resource_manager.configure_calls.borrow(), 0);
    assert_eq!(*runtime.configure_calls.borrow(), 0);
}

// DUPLICATE JOB

#[test]
fn start_job_fails_when_job_id_already_exists() {
    let (use_case, resource_manager, runtime, code_repository) =
        create_use_case_with_mocks();

    runtime.set_get_jobs_results(vec![Ok(vec!["job-1".to_string()])]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(StartJobError::JobCreationFailed(message))
            if message == "Job job-1 already exists"
    ));

    assert_eq!(*resource_manager.configure_calls.borrow(), 0);
    assert_eq!(*runtime.configure_calls.borrow(), 0);

    // Nothing was started, so the running job must not be rolled back.
    assert_eq!(*runtime.stop_calls.borrow(), 0);
    assert_eq!(*runtime.cleanup_calls.borrow(), 0);
    assert_eq!(*resource_manager.stop_calls.borrow(), 0);
    assert!(code_repository.deleted_paths.borrow().is_empty());
}

// CODE REPOSITORY

#[test]
fn start_job_fails_when_code_repository_fails() {
    let resource_manager = Arc::new(MockResourceManager::new());
    let runtime = Arc::new(MockRuntime::new());

    let mut failing_repository = MockCodeRepository::new();
    failing_repository.fail_create = true;

    let use_case = StartJobUseCase::new(
        Arc::clone(&resource_manager),
        Arc::clone(&runtime),
        Arc::new(failing_repository),
    );

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(StartJobError::CodeRepositoryFailed(_))
    ));

    assert_eq!(*resource_manager.configure_calls.borrow(), 0);
    assert_eq!(*resource_manager.start_calls.borrow(), 0);

    assert_eq!(*runtime.configure_calls.borrow(), 0);
    assert_eq!(*runtime.start_calls.borrow(), 0);
    assert_eq!(*runtime.get_pid_calls.borrow(), 0);
}

// RESOURCE CONFIGURATION

#[test]
fn start_job_fails_when_resource_configuration_fails() {
    let (use_case, resource_manager, runtime, _) =
        create_use_case_with_mocks();

    resource_manager.set_configure_results(vec![
        Err(ResourceManagerError::StateLockPoisoned(
            "Mock lock failure".to_string(),
        )),
    ]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(StartJobError::ResourceConfigurationFailed(_))
    ));

    assert_eq!(*resource_manager.configure_calls.borrow(), 1);
    assert_eq!(*resource_manager.start_calls.borrow(), 0);

    assert_eq!(*runtime.configure_calls.borrow(), 0);
    assert_eq!(*runtime.start_calls.borrow(), 0);
}

// RUNTIME CONFIGURATION

#[test]
fn start_job_fails_when_runtime_configuration_fails() {
    let (use_case, resource_manager, runtime, _) =
        create_use_case_with_mocks();

    runtime.set_configure_results(vec![
        Err(RuntimeError::Start(
            StartRuntimeError::ProcessStateNotFound,
        )),
    ]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(StartJobError::RuntimeConfigurationFailed(_))
    ));

    assert_eq!(*resource_manager.configure_calls.borrow(), 1);
    assert_eq!(*resource_manager.start_calls.borrow(), 0);

    assert_eq!(*runtime.configure_calls.borrow(), 1);
    assert_eq!(*runtime.start_calls.borrow(), 0);
}

// RUNTIME START

#[test]
fn start_job_fails_when_runtime_start_fails() {
    let (use_case, resource_manager, runtime, _) =
        create_use_case_with_mocks();

    runtime.set_start_results(vec![
        Err(RuntimeError::Start(
            StartRuntimeError::ProcessStateNotFound,
        )),
    ]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(StartJobError::RuntimeStartFailed(_))
    ));

    assert_eq!(*runtime.configure_calls.borrow(), 1);
    assert_eq!(*runtime.start_calls.borrow(), 1);
    assert_eq!(*runtime.get_pid_calls.borrow(), 0);

    assert_eq!(*resource_manager.start_calls.borrow(), 0);
}

// PID RETRIEVAL

#[test]
fn start_job_fails_when_pid_retrieval_fails() {
    let (use_case, resource_manager, runtime, _) =
        create_use_case_with_mocks();

    runtime.set_get_pid_results(vec![
        Err("PID retrieval failed".to_string()),
    ]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(StartJobError::GetPidFailed(message))
            if message == "PID retrieval failed"
    ));

    assert_eq!(*runtime.configure_calls.borrow(), 1);
    assert_eq!(*runtime.start_calls.borrow(), 1);
    assert_eq!(*runtime.get_pid_calls.borrow(), 1);

    assert_eq!(*resource_manager.start_calls.borrow(), 0);
}

// RESOURCE START

#[test]
fn start_job_fails_when_resource_start_fails() {
    let (use_case, resource_manager, runtime, _) =
        create_use_case_with_mocks();

    resource_manager.set_start_results(vec![
        Err(ResourceManagerError::StateLockPoisoned(
            "Mock lock failure".to_string(),
        )),
    ]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(StartJobError::ResourceStartFailed(_))
    ));

    assert_eq!(*runtime.configure_calls.borrow(), 1);
    assert_eq!(*runtime.start_calls.borrow(), 1);
    assert_eq!(*runtime.get_pid_calls.borrow(), 1);

    assert_eq!(*resource_manager.configure_calls.borrow(), 1);
    assert_eq!(*resource_manager.start_calls.borrow(), 1);
}
// ROLLBACK

const JOB_DIRECTORY: &str = "/app/GT-Cloud/job-1";

fn assert_rollback_calls(
    resource_manager: &MockResourceManager,
    runtime: &MockRuntime,
    code_repository: &MockCodeRepository,
    runtime_stop_calls: usize,
    runtime_cleanup_calls: usize,
    resource_stop_calls: usize,
    deleted_paths: Vec<String>,
) {
    assert_eq!(*runtime.stop_calls.borrow(), runtime_stop_calls);
    assert_eq!(*runtime.cleanup_calls.borrow(), runtime_cleanup_calls);
    assert_eq!(*resource_manager.stop_calls.borrow(), resource_stop_calls);
    assert_eq!(*code_repository.deleted_paths.borrow(), deleted_paths);
}

#[test]
fn start_job_does_not_roll_back_on_success() {
    let (use_case, resource_manager, runtime, code_repository) =
        create_use_case_with_mocks();

    let response = use_case.start_job(create_request());

    assert!(!response.is_error);
    assert_rollback_calls(
        &resource_manager,
        &runtime,
        &code_repository,
        0,
        0,
        0,
        vec![],
    );
}

#[test]
fn start_job_does_not_roll_back_when_job_creation_fails() {
    let (use_case, resource_manager, runtime, code_repository) =
        create_use_case_with_mocks();

    let mut request = create_request();
    request.cpu = 0.0;

    let response = use_case.start_job(request);

    assert!(response.is_error);
    assert_rollback_calls(
        &resource_manager,
        &runtime,
        &code_repository,
        0,
        0,
        0,
        vec![],
    );
}

#[test]
fn start_job_does_not_roll_back_when_code_repository_fails() {
    let resource_manager = Arc::new(MockResourceManager::new());
    let runtime = Arc::new(MockRuntime::new());
    let code_repository = Arc::new(MockCodeRepository {
        fail_create: true,
        ..Default::default()
    });

    let use_case = StartJobUseCase::new(
        Arc::clone(&resource_manager),
        Arc::clone(&runtime),
        Arc::clone(&code_repository),
    );

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert_rollback_calls(
        &resource_manager,
        &runtime,
        &code_repository,
        0,
        0,
        0,
        vec![],
    );
}

#[test]
fn start_job_deletes_code_when_resource_configuration_fails() {
    let (use_case, resource_manager, runtime, code_repository) =
        create_use_case_with_mocks();

    resource_manager.set_configure_results(vec![
        Err(ResourceManagerError::StateLockPoisoned(
            "Mock lock failure".to_string(),
        )),
    ]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert_rollback_calls(
        &resource_manager,
        &runtime,
        &code_repository,
        0,
        0,
        0,
        vec![JOB_DIRECTORY.to_string()],
    );
}

#[test]
fn start_job_releases_resources_when_runtime_configuration_fails() {
    let (use_case, resource_manager, runtime, code_repository) =
        create_use_case_with_mocks();

    runtime.set_configure_results(vec![
        Err(RuntimeError::Start(
            StartRuntimeError::ProcessStateNotFound,
        )),
    ]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert_rollback_calls(
        &resource_manager,
        &runtime,
        &code_repository,
        0,
        0,
        1,
        vec![JOB_DIRECTORY.to_string()],
    );
}

#[test]
fn start_job_cleans_up_runtime_when_runtime_start_fails() {
    let (use_case, resource_manager, runtime, code_repository) =
        create_use_case_with_mocks();

    runtime.set_start_results(vec![
        Err(RuntimeError::Start(
            StartRuntimeError::ProcessStateNotFound,
        )),
    ]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert_rollback_calls(
        &resource_manager,
        &runtime,
        &code_repository,
        0,
        1,
        1,
        vec![JOB_DIRECTORY.to_string()],
    );
}

#[test]
fn start_job_stops_process_when_pid_retrieval_fails() {
    let (use_case, resource_manager, runtime, code_repository) =
        create_use_case_with_mocks();

    runtime.set_get_pid_results(vec![
        Err("PID retrieval failed".to_string()),
    ]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert_rollback_calls(
        &resource_manager,
        &runtime,
        &code_repository,
        1,
        1,
        1,
        vec![JOB_DIRECTORY.to_string()],
    );
}

#[test]
fn start_job_stops_process_when_resource_start_fails() {
    let (use_case, resource_manager, runtime, code_repository) =
        create_use_case_with_mocks();

    resource_manager.set_start_results(vec![
        Err(ResourceManagerError::StateLockPoisoned(
            "Mock lock failure".to_string(),
        )),
    ]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert_rollback_calls(
        &resource_manager,
        &runtime,
        &code_repository,
        1,
        1,
        1,
        vec![JOB_DIRECTORY.to_string()],
    );
}

#[test]
fn start_job_returns_original_error_when_rollback_fails() {
    let resource_manager = Arc::new(MockResourceManager::new());
    let runtime = Arc::new(MockRuntime::new());
    let code_repository = Arc::new(MockCodeRepository {
        fail_delete: true,
        ..Default::default()
    });

    let use_case = StartJobUseCase::new(
        Arc::clone(&resource_manager),
        Arc::clone(&runtime),
        Arc::clone(&code_repository),
    );

    resource_manager.set_start_results(vec![
        Err(ResourceManagerError::StateLockPoisoned(
            "Mock lock failure".to_string(),
        )),
    ]);
    resource_manager.set_stop_results(vec![
        Err(ResourceManagerError::StateLockPoisoned(
            "Mock lock failure".to_string(),
        )),
    ]);
    runtime.set_stop_results(vec![
        Err(RuntimeError::Start(
            StartRuntimeError::ProcessStateNotFound,
        )),
    ]);
    runtime.set_cleanup_results(vec![
        Err("Mock cleanup failure".to_string()),
    ]);

    let response = use_case.start_job(create_request());

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(StartJobError::ResourceStartFailed(_))
    ));
    assert_rollback_calls(
        &resource_manager,
        &runtime,
        &code_repository,
        1,
        1,
        1,
        vec![JOB_DIRECTORY.to_string()],
    );
}
