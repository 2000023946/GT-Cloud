
#[cfg(test)]
mod tests {
    use super::*;

    use axum::{
        body::{to_bytes, Body},
        http::{Request, StatusCode},
        routing::delete,
        Router,
    };

    use std::sync::Arc;
    use tower::ServiceExt;

    use crate::{
        app::{
            i_app::IApp,
            mock_app::{MockApp, MockResponse},
        },
        applications::stop_job::stop_job_response::{
            StopJobError,
            StopJobResponse,
        },
        handlers::{
            handler_state::HandlerState,
            stop_job::stop_job_handler::stop_job_handler,
        },
    };

    async fn execute_handler(
        app: Arc<dyn IApp>,
        job_id: &str,
    ) -> (StatusCode, Vec<u8>) {
        let state = HandlerState { app };

        let router = Router::new()
            .route("/delete_job/{job_id}", delete(stop_job_handler))
            .with_state(state);

        let request = Request::builder()
            .method("DELETE")
            .uri(format!("/delete_job/{}", job_id))
            .body(Body::empty())
            .unwrap();

        let response = router.oneshot(request).await.unwrap();

        let status = response.status();

        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        (status, body.to_vec())
    }

    // SUCCESS

    #[tokio::test]
    async fn stop_job_success() {
        let app: Arc<dyn IApp> =
            Arc::new(MockApp::new(MockResponse::Success));

        let (status, body) =
            execute_handler(app, "job-123").await;

        let response: StopJobResponse =
            serde_json::from_slice(&body).unwrap();

        assert_eq!(status, StatusCode::OK);
        assert!(!response.is_error);
        assert_eq!(response.message, "Mock job stopped");
        assert!(response.error.is_none());
    }

    // JOB NOT FOUND

    #[tokio::test]
    async fn stop_job_not_found() {
        let app: Arc<dyn IApp> =
            Arc::new(MockApp::new(MockResponse::JobNotFound));

        let (status, body) =
            execute_handler(app, "job-456").await;

        let response: StopJobResponse =
            serde_json::from_slice(&body).unwrap();

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StopJobError::JobNotFound(_))
        ));
    }

    // RUNTIME SYSTEM ERROR

    #[tokio::test]
    async fn stop_job_runtime_system_error() {
        let app: Arc<dyn IApp> =
            Arc::new(MockApp::new(MockResponse::RuntimeSystemError));

        let (status, body) =
            execute_handler(app, "job-456").await;

        let response: StopJobResponse =
            serde_json::from_slice(&body).unwrap();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StopJobError::RuntimeSystemError(_))
        ));
    }

    // RUNTIME CLEANUP

    #[tokio::test]
    async fn stop_job_runtime_cleanup_failed() {
        let app: Arc<dyn IApp> =
            Arc::new(MockApp::new(MockResponse::RuntimeCleanupFailed));

        let (status, body) =
            execute_handler(app, "job-456").await;

        let response: StopJobResponse =
            serde_json::from_slice(&body).unwrap();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StopJobError::RuntimeCleanupFailed(_))
        ));
    }

    // RESOURCE STOP

    #[tokio::test]
    async fn stop_job_resource_stop_failed() {
        let app: Arc<dyn IApp> =
            Arc::new(MockApp::new(MockResponse::ResourceStopFailed));

        let (status, body) =
            execute_handler(app, "job-456").await;

        let response: StopJobResponse =
            serde_json::from_slice(&body).unwrap();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StopJobError::ResourceStopFailed(_))
        ));
    }

    // CODE DELETION

    #[tokio::test]
    async fn stop_job_code_deletion_failed() {
        let app: Arc<dyn IApp> =
            Arc::new(MockApp::new(MockResponse::CodeDeletionFailed));

        let (status, body) =
            execute_handler(app, "job-456").await;

        let response: StopJobResponse =
            serde_json::from_slice(&body).unwrap();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(response.is_error);
        assert!(matches!(
            response.error,
            Some(StopJobError::CodeDeletionFailed(_))
        ));
    }
}
