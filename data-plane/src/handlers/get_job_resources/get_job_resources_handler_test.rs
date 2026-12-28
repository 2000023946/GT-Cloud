
use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use tower::ServiceExt;

use crate::{
    app::{
        i_app::IApp,
        mock_app::{MockApp, MockResponse},
    },
    applications::get_job_resources::get_job_resources_response::{
        GetJobResourcesError,
        GetJobResourcesResponse,
    },
    handlers::{
        get_job_resources::get_job_resources_handler::get_job_resources_handler,
        handler_state::HandlerState,
    },
};

fn create_router(app: Arc<dyn IApp>) -> Router {
    let state = HandlerState { app };

    Router::new()
        .route("/jobs/{job_id}/resources", get(get_job_resources_handler))
        .with_state(state)
}

async fn execute_request(app: Arc<dyn IApp>) -> axum::response::Response {
    let router = create_router(app);

    router
        .oneshot(
            Request::builder()
                .uri("/jobs/job-123/resources")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn test_get_job_resources_success() {
    let app: Arc<dyn IApp> =
        Arc::new(MockApp::new(MockResponse::Success));

    let response = execute_request(app).await;

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let response: GetJobResourcesResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(response.cpu_usage, 50.0);
    assert_eq!(response.memory_usage, 1024.0);
    assert!(!response.is_error);
    assert!(response.error.is_none());
}

#[tokio::test]
async fn test_get_job_resources_cpu_retrieval_failed() {
    let app: Arc<dyn IApp> =
        Arc::new(MockApp::new(MockResponse::CpuRetrievalFailed));

    let response = execute_request(app).await;

    assert_eq!(
        response.status(),
        StatusCode::INTERNAL_SERVER_ERROR
    );

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let response: GetJobResourcesResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "CPU usage retrieval failed: Mock CPU retrieval failure"
    );
    assert_eq!(response.cpu_usage, 0.0);
    assert_eq!(response.memory_usage, 0.0);

    assert!(matches!(
        response.error,
        Some(GetJobResourcesError::CpuRetrievalFailed(_))
    ));
}

#[tokio::test]
async fn test_get_job_resources_memory_retrieval_failed() {
    let app: Arc<dyn IApp> =
        Arc::new(MockApp::new(MockResponse::MemoryRetrievalFailed));

    let response = execute_request(app).await;

    assert_eq!(
        response.status(),
        StatusCode::INTERNAL_SERVER_ERROR
    );

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let response: GetJobResourcesResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response.is_error);
    assert_eq!(
        response.message,
        "Memory usage retrieval failed: Mock memory retrieval failure"
    );
    assert_eq!(response.cpu_usage, 0.0);
    assert_eq!(response.memory_usage, 0.0);

    assert!(matches!(
        response.error,
        Some(GetJobResourcesError::MemoryRetrievalFailed(_))
    ));
}
