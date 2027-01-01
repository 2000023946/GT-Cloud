use std::sync::Arc;

use crate::{app::{app::App, i_app::IApp}, applications::start_job::start_job_request::StartJobRequest};



#[test]
fn test_new() {
    let app = App::new();

    let infrastructure = app.bootstrap.infrastructure();

    assert!(Arc::ptr_eq(
        &infrastructure.runtime(),
        &app.bootstrap.infrastructure().runtime()
    ));

    assert!(Arc::ptr_eq(
        &infrastructure.resource_manager(),
        &app.bootstrap.infrastructure().resource_manager()
    ));

    assert!(Arc::ptr_eq(
        &infrastructure.code_repository(),
        &app.bootstrap.infrastructure().code_repository()
    ));

    assert!(Arc::ptr_eq(
        &infrastructure.logs_reader(),
        &app.bootstrap.infrastructure().logs_reader()
    ));

    assert!(Arc::ptr_eq(
        &infrastructure.working_directory_manager(),
        &app.bootstrap.infrastructure().working_directory_manager()
    ));
}

#[test]
fn test_start_job() {
    let app = App::new();

    let request = StartJobRequest::new(
        "test-job-1".to_string(),
        "Test Job".to_string(),
        1.0,
        512.0,
        "/tmp/test-job".to_string(),
        b"fn main() { println!(\"Hello World\"); }".to_vec(),
        "cargo run".to_string(),
        vec![]
    ).unwrap();

    let response = app.start_job(request);

    assert!(!response.is_error, "{}", response.message);
    assert!(!response.message.is_empty());
}

use crate::applications::stop_job::stop_job_request::StopJobRequest;

#[test]
fn test_stop_job() {
    let app = App::new();

    let start_request = StartJobRequest::new(
        "test-job-2".to_string(),
        "Test Job".to_string(),
        1.0,
        512.0,
        "/tmp/test-job-2".to_string(),
        b"fn main() { println!(\"Hello World\"); }".to_vec(),
        "cargo run".to_string(),
        vec![]
    ).unwrap();

    let start_response = app.start_job(start_request);
    assert!(!start_response.is_error, "{}", start_response.message);

    let request = StopJobRequest {
        job_id: "test-job-2".to_string(),
    };

    let response = app.stop_job(request);

    assert!(!response.is_error, "{}", response.message);
}

#[test]
fn test_get_jobs() {
    let app = App::new();

    let request = StartJobRequest::new(
        "test-job-3".to_string(),
        "Test Job".to_string(),
        1.0,
        512.0,
        "/tmp/test-job-3".to_string(),
        b"fn main() { println!(\"Hello World\"); }".to_vec(),
        "cargo run".to_string(),
        vec![]
    ).unwrap();

    let start_response = app.start_job(request);
    assert!(!start_response.is_error, "{}", start_response.message);

    let response = app.get_jobs();

    assert!(!response.is_error, "{}", response.message);
    assert!(
        response.jobs.contains(&"test-job-3".to_string()),
        "Expected test-job-3 in returned jobs: {:?}",
        response.jobs
    );
}

use crate::applications::get_job_logs::get_job_logs_request::GetJobLogsRequest;

#[test]
fn test_get_job_logs() {
    let app = App::new();

    let request = StartJobRequest::new(
        "test-job-4".to_string(),
        "Test Job".to_string(),
        1.0,
        512.0,
        "/tmp/test-job-4".to_string(),
        b"echo hello".to_vec(),
        "echo Hello World".to_owned(),
        vec![]
    ).unwrap();

    let start_response = app.start_job(request);
    assert!(!start_response.is_error, "{}", start_response.message);
    std::thread::sleep(std::time::Duration::from_secs(1));
    let request = GetJobLogsRequest::new("test-job-4".to_string()).unwrap();

    let response = app.get_job_logs(request);

    assert!(!response.is_error, "{}", response.message);
    assert!(
        response.stdout.contains("Hello World"),
        "Expected stdout to contain 'Hello World', got: {}",
        response.stdout
    );
}
use crate::applications::get_job_resources::get_job_resources_request::GetJobResourcesRequest;

#[test]
fn test_get_job_resources() {
    let app = App::new();

    let start_request = StartJobRequest::new(
        "test-job-5".to_string(),
        "Test Job".to_string(),
        1.0,
        512.0,
        "/tmp/test-job-5".to_string(),
        b"echo hello".to_vec(),
        "echo hello".to_string(),
        vec![]
    ).unwrap();

    let start_response = app.start_job(start_request);
    assert!(!start_response.is_error, "{}", start_response.message);
    std::thread::sleep(std::time::Duration::from_secs(1));
    let request = GetJobResourcesRequest::new(
        "test-job-5".to_string()
    ).unwrap();

    let response = app.get_job_resources(request);

    assert!(!response.is_error, "{}", response.message);
}

#[test]
fn test_reset() {
    let app = App::new();

    let response = app.reset();

    assert!(response.is_ok());
}

#[test]
fn test_reset_removes_all_jobs() {
    let app = App::new();

    for job_id in ["reset-job-1", "reset-job-2", "reset-job-3"] {
        let request = StartJobRequest::new(
            job_id.to_string(),
            "Reset Test Job".to_string(),
            1.0,
            512.0,
            format!("/tmp/{}", job_id),
            b"echo hello".to_vec(),
            "echo hello".to_string(),
            vec![],
        )
        .unwrap();

        let response = app.start_job(request);
        assert!(!response.is_error, "{}", response.message);
    }

    let before_reset = app.get_jobs();

    assert!(!before_reset.is_error);
    assert_eq!(before_reset.jobs.len(), 3);

    let reset_response = app.reset();

    assert!(reset_response.is_ok());

    let after_reset = app.get_jobs();

    assert!(!after_reset.is_error);
    assert!(
        after_reset.jobs.is_empty(),
        "Expected no jobs after reset, found: {:?}",
        after_reset.jobs
    );
}