
use crate::{
    app::{
        i_app::IApp,
        mock_app::{MockApp, MockResponse},
    },
    applications::{
        get_job_logs::get_job_logs_request::GetJobLogsRequest,
        get_job_resources::get_job_resources_request::GetJobResourcesRequest,
        start_job::start_job_request::StartJobRequest,
        stop_job::stop_job_request::StopJobRequest,
        stop_job::stop_job_response::StopJobError,
    },
};

fn create_start_job_request() -> StartJobRequest {
    StartJobRequest::new(
        "test-job-1".to_string(),
        "Test Job".to_string(),
        1.0,
        512.0,
        "/tmp/test-job".to_string(),
        b"fn main() {}".to_vec(),
        "cargo run".to_string(),
        vec![],
    )
    .unwrap()
}

// START JOB TESTS

#[test]
fn test_mock_app_start_job_success() {
    let app = MockApp::new(MockResponse::Success);

    let response = app.start_job(create_start_job_request());

    assert!(!response.is_error);
    assert_eq!(response.message, "Mock job started");
    assert!(response.error.is_none());
}

#[test]
fn test_mock_app_start_job_creation_failed() {
    let app = MockApp::new(MockResponse::JobCreationFailed);

    let response = app.start_job(create_start_job_request());

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Job creation failed: Mock job creation failure"
    );
    assert!(response.error.is_some());
}

#[test]
fn test_mock_app_start_job_code_repository_failed() {
    let app = MockApp::new(MockResponse::CodeRepositoryFailed);

    let response = app.start_job(create_start_job_request());

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Code repository failed: Mock code repository failure"
    );
    assert!(response.error.is_some());
}

#[test]
fn test_mock_app_start_job_resource_configuration_failed() {
    let app = MockApp::new(MockResponse::ResourceConfigurationFailed);

    let response = app.start_job(create_start_job_request());

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Resource configuration failed: Mock resource configuration failure"
    );
    assert!(response.error.is_some());
}

#[test]
fn test_mock_app_start_job_runtime_configuration_failed() {
    let app = MockApp::new(MockResponse::RuntimeConfigurationFailed);

    let response = app.start_job(create_start_job_request());

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Runtime configuration failed: Mock runtime configuration failure"
    );
    assert!(response.error.is_some());
}

#[test]
fn test_mock_app_start_job_runtime_start_failed() {
    let app = MockApp::new(MockResponse::RuntimeStartFailed);

    let response = app.start_job(create_start_job_request());

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Runtime start failed: Mock runtime start failure"
    );
    assert!(response.error.is_some());
}

#[test]
fn test_mock_app_start_job_get_pid_failed() {
    let app = MockApp::new(MockResponse::GetPidFailed);

    let response = app.start_job(create_start_job_request());

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Getting process ID failed: Mock PID retrieval failure"
    );
    assert!(response.error.is_some());
}

#[test]
fn test_mock_app_start_job_resource_start_failed() {
    let app = MockApp::new(MockResponse::ResourceStartFailed);

    let response = app.start_job(create_start_job_request());

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Resource start failed: Mock resource start failure"
    );
    assert!(response.error.is_some());
}

// STOP JOB TESTS

#[test]
fn test_mock_app_stop_job_success() {
    let app = MockApp::new(MockResponse::Success);

    let response = app.stop_job(StopJobRequest {
        job_id: "job-1".to_string(),
    });

    assert!(!response.is_error);
    assert_eq!(response.message, "Mock job stopped");
    assert!(response.error.is_none());
}

#[test]
fn test_mock_app_stop_job_not_found() {
    let app = MockApp::new(MockResponse::JobNotFound);

    let response = app.stop_job(StopJobRequest {
        job_id: "job-1".to_string(),
    });

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Job not found: Mock job not found"
    );
    assert!(matches!(
        response.error,
        Some(StopJobError::JobNotFound(message))
            if message == "Mock job not found"
    ));
}

#[test]
fn test_mock_app_stop_job_runtime_system_error() {
    let app = MockApp::new(MockResponse::RuntimeSystemError);

    let response = app.stop_job(StopJobRequest {
        job_id: "job-1".to_string(),
    });

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Runtime system error: Mock runtime system error"
    );
    assert!(matches!(
        response.error,
        Some(StopJobError::RuntimeSystemError(message))
            if message == "Mock runtime system error"
    ));
}

#[test]
fn test_mock_app_stop_job_runtime_cleanup_failed() {
    let app = MockApp::new(MockResponse::RuntimeCleanupFailed);

    let response = app.stop_job(StopJobRequest {
        job_id: "job-1".to_string(),
    });

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Runtime cleanup failed: Mock runtime cleanup failure"
    );
    assert!(response.error.is_some());
}

#[test]
fn test_mock_app_stop_job_resource_stop_failed() {
    let app = MockApp::new(MockResponse::ResourceStopFailed);

    let response = app.stop_job(StopJobRequest {
        job_id: "job-1".to_string(),
    });

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Resource stop failed: Mock resource stop failure"
    );
    assert!(response.error.is_some());
}

#[test]
fn test_mock_app_stop_job_code_deletion_failed() {
    let app = MockApp::new(MockResponse::CodeDeletionFailed);

    let response = app.stop_job(StopJobRequest {
        job_id: "job-1".to_string(),
    });

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Code deletion failed: Mock code deletion failure"
    );
    assert!(response.error.is_some());
}

// GET JOBS TESTS

#[test]
fn test_mock_app_get_jobs_success() {
    let app = MockApp::new(MockResponse::Success);

    let response = app.get_jobs();

    assert!(!response.is_error);
    assert_eq!(response.jobs, vec!["job-1".to_string()]);
    assert!(response.error.is_none());
}

#[test]
fn test_mock_app_get_jobs_runtime_retrieval_failed() {
    let app = MockApp::new(MockResponse::RuntimeRetrievalFailed);

    let response = app.get_jobs();

    assert!(response.is_error);
    assert!(response.jobs.is_empty());
    assert_eq!(
        response.message,
        "Failed to retrieve jobs: Mock runtime retrieval failure"
    );
    assert!(response.error.is_some());
}

// GET JOB LOGS TESTS

#[test]
fn test_mock_app_get_job_logs_success() {
    let app = MockApp::new(MockResponse::Success);

    let request = GetJobLogsRequest::new("job-1".to_string()).unwrap();
    let response = app.get_job_logs(request);

    assert!(!response.is_error);
    assert_eq!(response.stdout, "Mock stdout");
    assert_eq!(response.stderr, "Mock stderr");
    assert!(response.error.is_none());
}

#[test]
fn test_mock_app_get_job_logs_directory_creation_failed() {
    let app = MockApp::new(MockResponse::DirectoryCreationFailed);

    let request = GetJobLogsRequest::new("job-1".to_string()).unwrap();
    let response = app.get_job_logs(request);

    assert!(response.is_error);
    assert!(response.stdout.is_empty());
    assert!(response.stderr.is_empty());
    assert_eq!(
        response.message,
        "Working directory creation failed: Mock directory creation failure"
    );
    assert!(response.error.is_some());
}

#[test]
fn test_mock_app_get_job_logs_stderr_retrieval_failed() {
    let app = MockApp::new(MockResponse::StderrRetrievalFailed);

    let request = GetJobLogsRequest::new("job-1".to_string()).unwrap();
    let response = app.get_job_logs(request);

    assert!(response.is_error);
    assert!(response.stdout.is_empty());
    assert!(response.stderr.is_empty());
    assert_eq!(
        response.message,
        "Stderr retrieval failed: Mock stderr retrieval failure"
    );
    assert!(response.error.is_some());
}

#[test]
fn test_mock_app_get_job_logs_stdout_retrieval_failed() {
    let app = MockApp::new(MockResponse::StdoutRetrievalFailed);

    let request = GetJobLogsRequest::new("job-1".to_string()).unwrap();
    let response = app.get_job_logs(request);

    assert!(response.is_error);
    assert!(response.stdout.is_empty());
    assert!(response.stderr.is_empty());
    assert_eq!(
        response.message,
        "Stdout retrieval failed: Mock stdout retrieval failure"
    );
    assert!(response.error.is_some());
}

// GET JOB RESOURCES TESTS

#[test]
fn test_mock_app_get_job_resources_success() {
    let app = MockApp::new(MockResponse::Success);

    let request = GetJobResourcesRequest::new("job-1".to_string()).unwrap();
    let response = app.get_job_resources(request);

    assert!(!response.is_error);
    assert_eq!(response.cpu_usage, 50.0);
    assert_eq!(response.memory_usage, 1024.0);
    assert!(response.error.is_none());
}

#[test]
fn test_mock_app_get_job_resources_cpu_retrieval_failed() {
    let app = MockApp::new(MockResponse::CpuRetrievalFailed);

    let request = GetJobResourcesRequest::new("job-1".to_string()).unwrap();
    let response = app.get_job_resources(request);

    assert!(response.is_error);
    assert_eq!(response.cpu_usage, 0.0);
    assert_eq!(response.memory_usage, 0.0);
    assert_eq!(
        response.message,
        "CPU usage retrieval failed: Mock CPU retrieval failure"
    );
    assert!(response.error.is_some());
}

#[test]
fn test_mock_app_get_job_resources_memory_retrieval_failed() {
    let app = MockApp::new(MockResponse::MemoryRetrievalFailed);

    let request = GetJobResourcesRequest::new("job-1".to_string()).unwrap();
    let response = app.get_job_resources(request);

    assert!(response.is_error);
    assert_eq!(response.cpu_usage, 0.0);
    assert_eq!(response.memory_usage, 0.0);
    assert_eq!(
        response.message,
        "Memory usage retrieval failed: Mock memory retrieval failure"
    );
    assert!(response.error.is_some());
}


// RESET TESTS

#[test]
fn test_mock_app_reset_success() {
    let app = MockApp::new(MockResponse::Success);

    let response = app.reset();

    assert!(response.is_ok());
}

#[test]
fn test_mock_app_reset_failed() {
    let app = MockApp::new(MockResponse::DeleteAllJobsFailed);

    let response = app.reset();

    assert!(response.is_err());
    assert_eq!(
        response.unwrap_err(),
        "Mock delete all jobs failure"
    );
}