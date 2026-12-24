use std::sync::Arc;

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use tower::ServiceExt;

use crate::{
    app::{
        i_app::IApp,
        mock_app::{MockApp, MockResponse},
    },
    create_application_state_with,
    create_router,
};

pub fn create_test_app(response: MockResponse) -> Arc<dyn IApp> {
    Arc::new(MockApp::new(response))
}

pub fn create_test_router(response: MockResponse) -> Router {
    let app = create_test_app(response);
    let state = create_application_state_with(app);

    create_router(state)
}

pub async fn execute_request(
    router: Router,
    request: Request<Body>,
) -> (StatusCode, Vec<u8>) {
    let response = router.oneshot(request).await.unwrap();

    let status = response.status();

    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    (status, body.to_vec())
}