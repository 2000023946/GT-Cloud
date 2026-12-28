
use axum::{
    body::Body,
    http::{Request, StatusCode},
};

use crate::{
    app::mock_app::MockResponse,
    applications::get_job_resources::get_job_resources_response::{
        GetJobResourcesError,
        GetJobResourcesResponse,
    },
};

use super::super::test_helpers::{
    create_test_router,
    execute_request,
};

#[tokio::test]
async fn get_job_resources_returns_success() {
    let router = create_test_router(MockResponse::Success);

    let request = Request::builder()
        .method("GET")
        .uri("/job_resources/job-123")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::OK);

    let response: GetJobResourcesResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(response.cpu_usage, 50.0);
    assert_eq!(response.memory_usage, 1024.0);
    assert!(!response.is_error);
    assert!(response.error.is_none());
}

#[tokio::test]
async fn get_job_resources_returns_cpu_retrieval_failed() {
    let router = create_test_router(MockResponse::CpuRetrievalFailed);

    let request = Request::builder()
        .method("GET")
        .uri("/job_resources/job-123")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);

    let response: GetJobResourcesResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response.is_error);
    assert_eq!(response.cpu_usage, 0.0);
    assert_eq!(response.memory_usage, 0.0);

    assert!(matches!(
        response.error,
        Some(GetJobResourcesError::CpuRetrievalFailed(_))
    ));
}

#[tokio::test]
async fn get_job_resources_returns_memory_retrieval_failed() {
    let router = create_test_router(MockResponse::MemoryRetrievalFailed);

    let request = Request::builder()
        .method("GET")
        .uri("/job_resources/job-123")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);

    let response: GetJobResourcesResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response.is_error);
    assert_eq!(response.cpu_usage, 0.0);
    assert_eq!(response.memory_usage, 0.0);

    assert!(matches!(
        response.error,
        Some(GetJobResourcesError::MemoryRetrievalFailed(_))
    ));
}
