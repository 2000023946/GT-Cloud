use axum::{
    body::Body,
    http::{Request, StatusCode},
};

use crate::{
    app::mock_app::MockResponse,
    applications::get_jobs::get_jobs_response::{
        GetJobsError,
        GetJobsResponse,
    },
};

use super::super::test_helpers::{
    create_test_router,
    execute_request,
};

#[tokio::test]
async fn get_jobs_returns_success() {
    let router = create_test_router(MockResponse::Success);

    let request = Request::builder()
        .method("GET")
        .uri("/jobs")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::OK);

    let response: GetJobsResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(response.jobs, vec!["job-1".to_string()]);
    assert!(!response.is_error);
    assert_eq!(response.message, "Jobs successfully retrieved!");
    assert!(response.error.is_none());
}

#[tokio::test]
async fn get_jobs_returns_runtime_retrieval_failed() {
    let router = create_test_router(MockResponse::RuntimeRetrievalFailed);

    let request = Request::builder()
        .method("GET")
        .uri("/jobs")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);

    let response: GetJobsResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response.is_error);
    assert!(response.jobs.is_empty());

    assert!(matches!(
        response.error,
        Some(GetJobsError::RuntimeRetrievalFailed(_))
    ));
}