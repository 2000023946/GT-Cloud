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
#[tokio::test]
async fn start_job_rejects_missing_fields() {
    let router = create_test_router(MockResponse::Success);

    let request = Request::builder()
        .method("POST")
        .uri("/start_job")
        .header("content-type", "application/json")
        .body(Body::from(r#"{"id":"job-1","name":"job"}"#))
        .unwrap();

    let (status, _) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn start_job_rejects_wrong_field_types() {
    let router = create_test_router(MockResponse::Success);

    let request = Request::builder()
        .method("POST")
        .uri("/start_job")
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::json!({
                "id": "job-1",
                "name": "job",
                "cpu": "two",
                "memory": 128,
                "path": "a.py",
                "file": [1],
                "command": "python3 a.py",
                "environment": [],
            })
            .to_string(),
        ))
        .unwrap();

    let (status, _) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn start_job_rejects_missing_content_type() {
    let router = create_test_router(MockResponse::Success);

    let request = Request::builder()
        .method("POST")
        .uri("/start_job")
        .body(Body::from("{}"))
        .unwrap();

    let (status, _) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

// The control plane sends the file as a JSON number array, so a body above the
// default 2 MB limit is rejected before it reaches the handler.
#[tokio::test]
async fn start_job_rejects_body_above_default_limit() {
    let router = create_test_router(MockResponse::Success);

    // 1 MB of code becomes about 3 MB of JSON numbers.
    let body = serde_json::json!({
        "id": "job-1",
        "name": "job",
        "cpu": 1,
        "memory": 128,
        "path": "a.py",
        "file": vec![97u8; 1024 * 1024],
        "command": "python3 a.py",
        "environment": [],
    })
    .to_string();

    let request = Request::builder()
        .method("POST")
        .uri("/start_job")
        .header("content-type", "application/json")
        .body(Body::from(body))
        .unwrap();

    let (status, _) = execute_request(router, request).await;

    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
}
