use axum::{
    body::Body,
    http::{Request, StatusCode},
};

use crate::{
    app::mock_app::MockResponse,
    applications::get_job_logs::get_job_logs_response::{
        GetJobLogsError,
        GetJobLogsResponse,
    },
};

use super::super::test_helpers::{
    create_test_router,
    execute_request,
};

#[tokio::test]
async fn get_job_logs_returns_success() {
    let router = create_test_router(MockResponse::Success);

    let request = Request::builder()
        .method("GET")
        .uri("/job_logs/job-123")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::OK);

    let response: GetJobLogsResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(!response.is_error);
    assert_eq!(response.stdout, "Mock stdout");
    assert_eq!(response.stderr, "Mock stderr");
    assert!(response.error.is_none());
}

#[tokio::test]
async fn get_job_logs_returns_directory_creation_failed() {
    let router = create_test_router(MockResponse::DirectoryCreationFailed);

    let request = Request::builder()
        .method("GET")
        .uri("/job_logs/job-123")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);

    let response: GetJobLogsResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(GetJobLogsError::DirectoryCreationFailed(_))
    ));
}

#[tokio::test]
async fn get_job_logs_returns_stderr_retrieval_failed() {
    let router = create_test_router(MockResponse::StderrRetrievalFailed);

    let request = Request::builder()
        .method("GET")
        .uri("/job_logs/job-123")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);

    let response: GetJobLogsResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(GetJobLogsError::StderrRetrievalFailed(_))
    ));
}

#[tokio::test]
async fn get_job_logs_returns_stdout_retrieval_failed() {
    let router = create_test_router(MockResponse::StdoutRetrievalFailed);

    let request = Request::builder()
        .method("GET")
        .uri("/job_logs/job-123")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);

    let response: GetJobLogsResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response.is_error);
    assert!(matches!(
        response.error,
        Some(GetJobLogsError::StdoutRetrievalFailed(_))
    ));
}