
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use axum::{
        extract::State,
        http::StatusCode,
    };

    use crate::{
        app::{
            i_app::IApp,
            mock_app::{MockApp, MockResponse},
        },
        applications::get_jobs::get_jobs_response::{
            GetJobsError,
            GetJobsResponse,
        },
        handlers::{
            get_jobs::get_jobs_handler::get_jobs_handler,
            handler_state::HandlerState,
        },
    };

    fn create_state(response: MockResponse) -> HandlerState {
        let app: Arc<dyn IApp> = Arc::new(MockApp::new(response));
        HandlerState { app }
    }

    #[tokio::test]
    async fn test_get_jobs_handler_success() {
        let state = create_state(MockResponse::Success);

        let result = get_jobs_handler(State(state)).await;

        assert!(result.is_ok());

        let response = result.unwrap().0;

        assert_eq!(response.jobs, vec!["job-1".to_string()]);
        assert!(!response.is_error);
        assert_eq!(response.message, "Jobs successfully retrieved!");
        assert!(response.error.is_none());
    }

    #[tokio::test]
    async fn test_get_jobs_handler_runtime_retrieval_failed() {
        let state = create_state(MockResponse::RuntimeRetrievalFailed);

        let result = get_jobs_handler(State(state)).await;

        assert!(result.is_err());

        let (status, response) = result.unwrap_err();
        let response = response.0;

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.jobs.is_empty());
        assert!(response.is_error);
        assert_eq!(
            response.message,
            "Failed to retrieve jobs: Mock runtime retrieval failure"
        );
        assert!(matches!(
            response.error,
            Some(GetJobsError::RuntimeRetrievalFailed(_))
        ));
    }
}
