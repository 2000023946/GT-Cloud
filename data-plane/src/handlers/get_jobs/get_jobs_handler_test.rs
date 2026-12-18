#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use axum::extract::State;

    use crate::app::i_app::IApp;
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
        stop_job::{
            stop_job_request::StopJobRequest,
            stop_job_response::StopJobResponse,
        },
    };
use crate::handlers::get_jobs::get_jobs_handler::get_jobs_handler;
use crate::handlers::handler_state::HandlerState;

    struct MockApp {
        jobs_response: GetJobsResponse,
    }

    impl IApp for MockApp {
        fn start_job(&self, _request: StartJobRequest) -> StartJobResponse {
            unimplemented!()
        }

        fn stop_job(&self, _request: StopJobRequest) -> StopJobResponse {
            unimplemented!()
        }

        fn get_jobs(&self) -> GetJobsResponse {
            GetJobsResponse {
                jobs: self.jobs_response.jobs.clone(),
                is_error: self.jobs_response.is_error,
                message: self.jobs_response.message.clone(),
            }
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
    async fn test_get_jobs_handler_success() {
        let expected_jobs = vec![
            "job-1".to_string(),
            "job-2".to_string(),
            "job-3".to_string(),
        ];

        let mock_app = MockApp {
            jobs_response: GetJobsResponse::success(expected_jobs.clone()),
        };

        let state = HandlerState {
            app: Arc::new(mock_app),
        };

        let result = get_jobs_handler(State(state)).await;
        let response = result.0;

        assert_eq!(response.jobs, expected_jobs);
        assert!(!response.is_error);
        assert_eq!(response.message, "");
    }

    #[tokio::test]
    async fn test_get_jobs_handler_error() {
        let expected_message = "Failed to retrieve jobs".to_string();

        let mock_app = MockApp {
            jobs_response: GetJobsResponse::error(expected_message.clone()),
        };

        let state = HandlerState {
            app: Arc::new(mock_app),
        };

        let result = get_jobs_handler(State(state)).await;
        let response = result.0;

        assert!(response.jobs.is_empty());
        assert!(response.is_error);
        assert_eq!(response.message, expected_message);
    }
}