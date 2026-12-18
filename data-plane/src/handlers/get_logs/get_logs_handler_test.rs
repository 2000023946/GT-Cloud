use std::sync::{Arc, Mutex};

use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use http_body_util::BodyExt;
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
    }, handlers::{
        get_logs::get_logs_handler::get_logs_handler, handler_state::HandlerState,
    },
};

struct MockApp {
    received_job_id: Mutex<Option<String>>,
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

    fn get_job_resources(
        &self,
        _: GetJobResourcesRequest,
    ) -> GetJobResourcesResponse {
        unimplemented!()
    }

    fn get_job_logs(
        &self,
        request: GetJobLogsRequest,
    ) -> GetJobLogsResponse {
        *self.received_job_id.lock().unwrap() = Some(request.job_id);

        GetJobLogsResponse::success(
            "stdout content".to_string(),
            "stderr content".to_string(),
        )
    }
}

#[tokio::test]
async fn test_get_logs_handler_success() {
    let mock_app = Arc::new(MockApp {
        received_job_id: Mutex::new(None),
    });

    let state = HandlerState {
        app: mock_app.clone(),
    };

    let app = Router::new()
        .route("/jobs/{job_id}/logs", get(get_logs_handler))
        .with_state(state);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/jobs/job-123/logs")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();

    let actual: GetJobLogsResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(!actual.is_error);
    assert_eq!(actual.stdout, "stdout content");
    assert_eq!(actual.stderr, "stderr content");

    assert_eq!(
        mock_app.received_job_id.lock().unwrap().as_deref(),
        Some("job-123")
    );
}