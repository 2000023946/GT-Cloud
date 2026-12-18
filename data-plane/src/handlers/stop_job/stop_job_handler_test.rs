
#[cfg(test)]
mod tests {
    use super::*;

    use axum::{
        body::{to_bytes, Body},
        http::{Request, StatusCode},
        routing::delete,
        Router,
    };
    use std::sync::{Arc, Mutex};
    use tower::ServiceExt;

    use crate::{app::i_app::IApp, handlers::stop_job::stop_job_handler::stop_job_handler};
    use crate::applications::{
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
        stop_job::stop_job_response::StopJobResponse,
    };
    use crate::handlers::handler_state::HandlerState;

    struct MockApp {
        response: StopJobResponse,
        received_job_id: Mutex<Option<String>>,
    }

    impl MockApp {
        fn new(response: StopJobResponse) -> Self {
            Self {
                response,
                received_job_id: Mutex::new(None),
            }
        }

        fn get_received_job_id(&self) -> Option<String> {
            self.received_job_id.lock().unwrap().clone()
        }
    }

    impl IApp for MockApp {
        fn start_job(&self, _: StartJobRequest) -> StartJobResponse {
            unimplemented!()
        }

        fn stop_job(
            &self,
            request: crate::applications::stop_job::stop_job_request::StopJobRequest,
        ) -> StopJobResponse {
            *self.received_job_id.lock().unwrap() = Some(request.job_id);

            StopJobResponse {
                is_error: self.response.is_error,
                is_success: self.response.is_success,
                message: self.response.message.clone(),
            }
        }

        fn get_jobs(&self) -> GetJobsResponse {
            unimplemented!()
        }

        fn get_job_logs(
            &self,
            _: GetJobLogsRequest,
        ) -> GetJobLogsResponse {
            unimplemented!()
        }

        fn get_job_resources(
            &self,
            _: GetJobResourcesRequest,
        ) -> GetJobResourcesResponse {
            unimplemented!()
        }
    }

    async fn execute_handler(
        mock_app: Arc<MockApp>,
        job_id: &str,
    ) -> (StatusCode, Vec<u8>) {
        let state = HandlerState {
            app: mock_app,
        };

        let app = Router::new()
            .route("/delete_job/{job_id}", delete(stop_job_handler))
            .with_state(state);

        let request = Request::builder()
            .method("DELETE")
            .uri(format!("/delete_job/{}", job_id))
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        let status = response.status();

        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        (status, body.to_vec())
    }

    #[tokio::test]
    async fn stop_job_success() {
        let mock_app = Arc::new(MockApp::new(
            StopJobResponse::success(),
        ));

        let (status, body) =
            execute_handler(mock_app.clone(), "job-123").await;

        let response: StopJobResponse =
            serde_json::from_slice(&body).unwrap();

        assert_eq!(status, StatusCode::OK);
        assert!(response.is_success);
        assert!(!response.is_error);
        assert_eq!(response.message, "");

        assert_eq!(
            mock_app.get_received_job_id(),
            Some("job-123".to_string())
        );
    }

    #[tokio::test]
    async fn stop_job_error() {
        let error_message = "Failed to stop job".to_string();

        let mock_app = Arc::new(MockApp::new(
            StopJobResponse::error(error_message.clone()),
        ));

        let (status, body) =
            execute_handler(mock_app.clone(), "job-456").await;

        let response: StopJobResponse =
            serde_json::from_slice(&body).unwrap();

        assert_eq!(status, StatusCode::OK);
        assert!(!response.is_success);
        assert!(response.is_error);
        assert_eq!(response.message, error_message);

        assert_eq!(
            mock_app.get_received_job_id(),
            Some("job-456".to_string())
        );
    }
}
