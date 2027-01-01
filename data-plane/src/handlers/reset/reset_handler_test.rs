use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::post,
    Router,
};
use http_body_util::BodyExt;
use tower::ServiceExt;

use crate::{
    app::{
        i_app::IApp,
        mock_app::{MockApp, MockResponse},
    },
    handlers::{
        handler_state::HandlerState,
        reset::reset_handler::reset_handler,
    },
};

async fn execute_handler(
    app: Arc<dyn IApp>,
) -> (StatusCode, Vec<u8>) {
    let state = HandlerState { app };

    let router = Router::new()
        .route("/reset", post(reset_handler))
        .with_state(state);

    let response = router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/reset")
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

// RESET SUCCESS

#[tokio::test]
async fn reset_handler_returns_no_content_on_success() {
    let app: Arc<dyn IApp> =
        Arc::new(MockApp::new(MockResponse::Success));

    let (status, body) = execute_handler(app).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_empty());
}

// RESET FAILURE

#[tokio::test]
async fn reset_handler_returns_internal_server_error_on_failure() {
    let app: Arc<dyn IApp> =
        Arc::new(MockApp::new(MockResponse::DeleteAllJobsFailed));

    let (status, body) = execute_handler(app).await;

    let actual = String::from_utf8(body).unwrap();

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(actual, "Mock delete all jobs failure");
}