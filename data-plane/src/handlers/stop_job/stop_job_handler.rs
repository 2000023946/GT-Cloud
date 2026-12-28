
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::applications::stop_job::{
    stop_job_request::StopJobRequest,
    stop_job_response::{StopJobError, StopJobResponse},
};
use crate::handlers::handler_state::HandlerState;

pub async fn stop_job_handler(
    State(state): State<HandlerState>,
    Path(job_id): Path<String>,
) -> Result<Json<StopJobResponse>, (StatusCode, Json<StopJobResponse>)> {
    let request = StopJobRequest { job_id };

    let response = state.app.stop_job(request);

    if !response.is_error {
        return Ok(Json(response));
    }

    let status = match response.error.as_ref().unwrap() {
        StopJobError::JobNotFound(_) => StatusCode::NOT_FOUND,
        StopJobError::RuntimeSystemError(_) => {
        StatusCode::INTERNAL_SERVER_ERROR
        }
        StopJobError::RuntimeCleanupFailed(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
        StopJobError::ResourceStopFailed(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
        StopJobError::CodeDeletionFailed(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    };

    Err((status, Json(response)))
}