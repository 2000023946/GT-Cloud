
use std::sync::{Arc, Mutex};

use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use tower::ServiceExt;

use crate::{
    app::i_app::IApp, applications::{
        get_job_logs::{
            get_job_logs_request::GetJobLogsRequest,
            get_job_logs_response::GetJobLogsResponse,
        },
        get_job_resources::{
            get_job_resources_request::GetJobResourcesRequest,
            get_job_resources_response::GetJobResourcesResponse,
        },
        get_jobs::get_jobs_response::GetJobsResponse,
        start_job::{
            start_job_request::StartJobRequest,
            start_job_response::StartJobResponse,
        },
        stop_job::{
            stop_job_request::StopJobRequest,
            stop_job_response::StopJobResponse,
        },
    }, handlers::{get_job_resources::get_job_resources_handler::get_job_resources_handler, handler_state::HandlerState},

};

struct MockApp {
    received_request: Mutex<Option<String>>,
    response: GetJobResourcesResponse,
}

impl IApp for MockApp {
    fn start_job(&self, _: StartJobRequest) -> StartJobResponse {
        unimplemented!()
    }

    fn stop_job(&self, _: StopJobRequest) -> StopJobResponse {
        unimplemented!()
    }

    fn get_jobs(&self) -> GetJobsResponse {
        unimplemented!()
    }

    fn get_job_logs(&self, _: GetJobLogsRequest) -> GetJobLogsResponse {
        unimplemented!()
    }

    fn get_job_resources(
        &self,
        request: GetJobResourcesRequest,
    ) -> GetJobResourcesResponse {
        *self.received_request.lock().unwrap() = Some(request.job_id);

        GetJobResourcesResponse {
            cpu_usage: self.response.cpu_usage,
            memory_usage: self.response.memory_usage,
            is_error: self.response.is_error,
            message: self.response.message.clone(),
        }
    }
}

fn create_router(app: Arc<dyn IApp>) -> Router {
    let state = HandlerState { app };

    Router::new()
        .route("/jobs/{job_id}/resources", get(get_job_resources_handler))
        .with_state(state)
}

#[tokio::test]
async fn test_get_job_resources_success() {
    let app = Arc::new(MockApp {
        received_request: Mutex::new(None),
        response: GetJobResourcesResponse::success(50.0, 1024.0),
    });

    let router = create_router(app.clone());

    let response = router
        .oneshot(
            Request::builder()
                .uri("/jobs/job-123/resources")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let response: GetJobResourcesResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(response.cpu_usage, 50.0);
    assert_eq!(response.memory_usage, 1024.0);
    assert!(!response.is_error);
}

#[tokio::test]
async fn test_get_job_resources_passes_correct_job_id() {
    let app = Arc::new(MockApp {
        received_request: Mutex::new(None),
        response: GetJobResourcesResponse::success(25.0, 512.0),
    });

    let router = create_router(app.clone());

    let response = router
        .oneshot(
            Request::builder()
                .uri("/jobs/job-456/resources")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let received = app.received_request.lock().unwrap();

    assert_eq!(received.as_deref(), Some("job-456"));
}

#[tokio::test]
async fn test_get_job_resources_returns_application_error() {
    let app = Arc::new(MockApp {
        received_request: Mutex::new(None),
        response: GetJobResourcesResponse::error(
            "Job not found".to_string(),
        ),
    });

    let router = create_router(app);

    let response = router
        .oneshot(
            Request::builder()
                .uri("/jobs/job-789/resources")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let response: GetJobResourcesResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response.is_error);
    assert_eq!(response.message, "Job not found");
    assert_eq!(response.cpu_usage, 0.0);
    assert_eq!(response.memory_usage, 0.0);
}
