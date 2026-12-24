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
async fn start_job_rejects_invalid_json() {
    let router = create_test_router(MockResponse::Success);

    let request = Request::builder()
        .method("POST")
        .uri("/start_job")
        .header("content-type", "application/json")
        .body(Body::from("{ invalid json }"))
        .unwrap();

    let (status, _) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}