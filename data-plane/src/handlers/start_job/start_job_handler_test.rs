
#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::Arc;

    use axum::{
        extract::State,
        Json,
        http::StatusCode,
    };

    use crate::{
        app::{
            i_app::IApp,
            mock_app::{MockApp, MockResponse},
        },
        applications::start_job::{
            start_job_request::StartJobRequest,
            start_job_response::{
                StartJobError,
                StartJobResponse,
            },
        },
        handlers::{
            handler_state::HandlerState,
            start_job::start_job_handler::start_job_handler,
        },
    };

    fn create_request() -> StartJobRequest {
        StartJobRequest::new(
            "1".to_string(),
            "test-job".to_string(),
            2.0,
            1024.0,
            "/tmp/test".to_string(),
            vec![1, 2, 3],
            "cargo run".to_string(),
            vec![],
        )
        .unwrap()
    }

    fn create_state(response: MockResponse) -> HandlerState {
        let app: Arc<dyn IApp> = Arc::new(MockApp::new(response));
        HandlerState { app }
    }

    #[tokio::test]
    async fn start_job_returns_success_response() {
        let state = create_state(MockResponse::Success);

        let result = start_job_handler(
            State(state),
            Json(create_request()),
        )
        .await;

        let Json(response) = result.unwrap();

        assert!(!response.is_error);
        assert_eq!(response.message, "Mock job started");
        assert!(response.error.is_none());
    }

    #[tokio::test]
    async fn start_job_returns_job_creation_failed() {
        let state = create_state(MockResponse::JobCreationFailed);

        let result = start_job_handler(
            State(state),
            Json(create_request()),
        )
        .await;

        let (status, Json(response)) = result.unwrap_err();

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StartJobError::JobCreationFailed(_))
        ));
    }

    #[tokio::test]
    async fn start_job_returns_code_repository_failed() {
        let state = create_state(MockResponse::CodeRepositoryFailed);

        let result = start_job_handler(
            State(state),
            Json(create_request()),
        )
        .await;

        let (status, Json(response)) = result.unwrap_err();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StartJobError::CodeRepositoryFailed(_))
        ));
    }

    #[tokio::test]
    async fn start_job_returns_resource_configuration_failed() {
        let state = create_state(MockResponse::ResourceConfigurationFailed);

        let result = start_job_handler(
            State(state),
            Json(create_request()),
        )
        .await;

        let (status, Json(response)) = result.unwrap_err();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StartJobError::ResourceConfigurationFailed(_))
        ));
    }

    #[tokio::test]
    async fn start_job_returns_runtime_configuration_failed() {
        let state = create_state(MockResponse::RuntimeConfigurationFailed);

        let result = start_job_handler(
            State(state),
            Json(create_request()),
        )
        .await;

        let (status, Json(response)) = result.unwrap_err();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StartJobError::RuntimeConfigurationFailed(_))
        ));
    }

    #[tokio::test]
    async fn start_job_returns_runtime_start_failed() {
        let state = create_state(MockResponse::RuntimeStartFailed);

        let result = start_job_handler(
            State(state),
            Json(create_request()),
        )
        .await;

        let (status, Json(response)) = result.unwrap_err();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.is_error);
        assert_eq!(
            response.message,
            "Runtime start failed: Mock runtime start failure"
        );
        assert!(matches!(
            response.error,
            Some(StartJobError::RuntimeStartFailed(_))
        ));
    }

    #[tokio::test]
    async fn start_job_returns_get_pid_failed() {
        let state = create_state(MockResponse::GetPidFailed);

        let result = start_job_handler(
            State(state),
            Json(create_request()),
        )
        .await;

        let (status, Json(response)) = result.unwrap_err();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StartJobError::GetPidFailed(_))
        ));
    }

    #[tokio::test]
    async fn start_job_returns_resource_start_failed() {
        let state = create_state(MockResponse::ResourceStartFailed);

        let result = start_job_handler(
            State(state),
            Json(create_request()),
        )
        .await;

        let (status, Json(response)) = result.unwrap_err();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StartJobError::ResourceStartFailed(_))
        ));
    }
}
