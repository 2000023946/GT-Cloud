
#[cfg(test)]
mod tests {
    use axum::Json;
use axum::extract::State;

use super::*;
    use std::sync::Arc;

    use crate::app::i_app::IApp;
    use crate::applications::start_job::start_job_request::StartJobRequest;
use crate::applications::start_job::start_job_response::StartJobResponse;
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
        stop_job::{
            stop_job_request::StopJobRequest,
            stop_job_response::StopJobResponse,
        },
    };

    use crate::handlers::handler_state::HandlerState;
use crate::handlers::start_job::start_job_handler::start_job_handler;

    struct MockApp {
        response: StartJobResponse,
    }

    impl IApp for MockApp {
        fn start_job(
            &self,
            _request: StartJobRequest,
        ) -> StartJobResponse {
            StartJobResponse {
                is_error: self.response.is_error,
                message: self.response.message.clone(),
            }
        }

        fn stop_job(&self, _request: StopJobRequest) -> StopJobResponse {
            unimplemented!()
        }

        fn get_jobs(&self) -> GetJobsResponse {
            unimplemented!()
        }

        fn get_job_logs(
            &self,
            _request: GetJobLogsRequest,
        ) -> GetJobLogsResponse {
            unimplemented!()
        }

        fn get_job_resources(
            &self,
            _request: GetJobResourcesRequest,
        ) -> GetJobResourcesResponse {
            unimplemented!()
        }
    }

    #[tokio::test]
    async fn start_job_returns_success_response() {
        // Arrange
        let mock_app = MockApp {
            response: StartJobResponse::create_success(
                "Job started successfully".to_string(),
            ),
        };

        let state = HandlerState {
            app: Arc::new(mock_app),
        };

        let request = StartJobRequest::new(
            "1".to_string(),
            "test-job".to_string(),
            2.0,
            1024.0,
            "/tmp/test".to_string(),
            vec![1, 2, 3],
            "cargo run".to_string(),
        ).unwrap();

        // Act
        let Json(response) =
            start_job_handler(
                State(state),
                Json(request),
            ).await;

        // Assert
        assert!(!response.is_error);
        assert_eq!(response.message, "Job started successfully");
    }

    #[tokio::test]
    async fn start_job_returns_error_response() {
        // Arrange
        let mock_app = MockApp {
            response: StartJobResponse::create_error(
                "Failed to start job".to_string(),
            ),
        };

        let state = HandlerState {
            app: Arc::new(mock_app),
        };

        let request = StartJobRequest::new(
            "1".to_string(),
            "test-job".to_string(),
            2.0,
            1024.0,
            "/tmp/test".to_string(),
            vec![1, 2, 3],
            "cargo run".to_string(),
        ).unwrap();

        // Act
        let Json(response) =
            start_job_handler(
                State(state),
                Json(request),
            ).await;

        // Assert
        assert!(response.is_error);
        assert_eq!(response.message, "Failed to start job");
    }
}
