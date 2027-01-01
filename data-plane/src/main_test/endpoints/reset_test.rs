use axum::{
    body::Body,
    http::{Request, StatusCode},
};

use crate::app::mock_app::MockResponse;

use super::super::test_helpers::{
    create_test_router,
    execute_request,
};

#[tokio::test]
async fn reset_returns_no_content_on_success() {
    let router = create_test_router(MockResponse::Success);

    let request = Request::builder()
        .method("DELETE")
        .uri("/reset")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_empty());
}

#[tokio::test]
async fn reset_returns_internal_server_error_on_failure() {
    let router = create_test_router(MockResponse::DeleteAllJobsFailed);

    let request = Request::builder()
        .method("DELETE")
        .uri("/reset")
        .body(Body::empty())
        .unwrap();

    let (status, body) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);

    let response = String::from_utf8(body).unwrap();

    assert_eq!(response, "Mock delete all jobs failure");
}