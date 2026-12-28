

use axum::{
    body::Body,
    http::{Request, StatusCode},
};

use crate::{
    app::mock_app::MockResponse,
    applications::stop_job::stop_job_response::StopJobResponse,
};

use super::super::test_helpers::{
    create_test_router,
    execute_request,
};

#[tokio::test]
async fn stop_job_returns_success() {
    let router = create_test_router(MockResponse::Success);

    let request = Request::builder()
        .method("DELETE")
        .uri("/delete_job/job-123")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::OK);

    let response: StopJobResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(!response.is_error);
    assert_eq!(response.message, "Mock job stopped");
    assert!(response.error.is_none());
}

#[tokio::test]
async fn stop_job_returns_not_found() {
    let router = create_test_router(MockResponse::JobNotFound);

    let request = Request::builder()
        .method("DELETE")
        .uri("/delete_job/job-123")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);

    let response: StopJobResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response.is_error);
    assert!(response.error.is_some());
}

#[tokio::test]
async fn stop_job_returns_runtime_system_error() {
    let router = create_test_router(MockResponse::RuntimeSystemError);

    let request = Request::builder()
        .method("DELETE")
        .uri("/delete_job/job-123")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);

    let response: StopJobResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response.is_error);
    assert!(response.error.is_some());
}
