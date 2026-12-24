
use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use http_body_util::BodyExt;
use tower::ServiceExt;

use crate::{
    app::{
        i_app::IApp,
        mock_app::{MockApp, MockResponse},
    },
    applications::get_job_logs::get_job_logs_response::{
        GetJobLogsError,
        GetJobLogsResponse,
    },
    handlers::{
        get_logs::get_logs_handler::get_logs_handler,
        handler_state::HandlerState,
    },
};

async fn execute_handler(
    app: Arc<dyn IApp>,
) -> (StatusCode, Vec<u8>) {
    let state = HandlerState { app };

    let router = Router::new()
        .route("/jobs/{job_id}/logs", get(get_logs_handler))
        .with_state(state);

    let response = router
        .oneshot(
            Request::builder()
                .uri("/jobs/job-123/logs")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let status = response.status();

    let body = response
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes();

    (status, body.to_vec())
}

#[tokio::test]
async fn get_logs_handler_returns_success() {
    let app: Arc<dyn IApp> =
        Arc::new(MockApp::new(MockResponse::Success));

    let (status, body) = execute_handler(app).await;

    let actual: GetJobLogsResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(status, StatusCode::OK);
    assert!(!actual.is_error);
    assert_eq!(actual.stdout, "Mock stdout");
    assert_eq!(actual.stderr, "Mock stderr");
    assert!(actual.error.is_none());
}

#[tokio::test]
async fn get_logs_handler_returns_directory_creation_failed() {
    let app: Arc<dyn IApp> =
        Arc::new(MockApp::new(MockResponse::DirectoryCreationFailed));

    let (status, body) = execute_handler(app).await;

    let actual: GetJobLogsResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(actual.is_error);
    assert_eq!(
        actual.message,
        "Working directory creation failed: Mock directory creation failure"
    );
    assert!(actual.stdout.is_empty());
    assert!(actual.stderr.is_empty());
    assert!(matches!(
        actual.error,
        Some(GetJobLogsError::DirectoryCreationFailed(_))
    ));
}

#[tokio::test]
async fn get_logs_handler_returns_stderr_retrieval_failed() {
    let app: Arc<dyn IApp> =
        Arc::new(MockApp::new(MockResponse::StderrRetrievalFailed));

    let (status, body) = execute_handler(app).await;

    let actual: GetJobLogsResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(actual.is_error);
    assert_eq!(
        actual.message,
        "Stderr retrieval failed: Mock stderr retrieval failure"
    );
    assert!(actual.stdout.is_empty());
    assert!(actual.stderr.is_empty());
    assert!(matches!(
        actual.error,
        Some(GetJobLogsError::StderrRetrievalFailed(_))
    ));
}

#[tokio::test]
async fn get_logs_handler_returns_stdout_retrieval_failed() {
    let app: Arc<dyn IApp> =
        Arc::new(MockApp::new(MockResponse::StdoutRetrievalFailed));

    let (status, body) = execute_handler(app).await;

    let actual: GetJobLogsResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(actual.is_error);
    assert_eq!(
        actual.message,
        "Stdout retrieval failed: Mock stdout retrieval failure"
    );
    assert!(actual.stdout.is_empty());
    assert!(actual.stderr.is_empty());
    assert!(matches!(
        actual.error,
        Some(GetJobLogsError::StdoutRetrievalFailed(_))
    ));
}
