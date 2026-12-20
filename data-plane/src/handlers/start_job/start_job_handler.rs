use axum::{
    Json,
    extract::State,
    http::StatusCode,
};

use crate::applications::start_job::{
    start_job_request::StartJobRequest,
    start_job_response::{StartJobError, StartJobResponse},
};
use crate::handlers::handler_state::HandlerState;

pub async fn start_job_handler(
    State(state): State<HandlerState>,
    Json(request): Json<StartJobRequest>,
) -> Result<Json<StartJobResponse>, (StatusCode, Json<StartJobResponse>)> {
    let response = state.app.start_job(request);

    if !response.is_error {
        return Ok(Json(response));
    }

    let status = match response.error.as_ref().unwrap() {
        StartJobError::JobCreationFailed(_) => StatusCode::BAD_REQUEST,

        StartJobError::CodeRepositoryFailed(_) => StatusCode::INTERNAL_SERVER_ERROR,

        StartJobError::ResourceConfigurationFailed(_) => StatusCode::INTERNAL_SERVER_ERROR,

        StartJobError::RuntimeConfigurationFailed(_) => StatusCode::INTERNAL_SERVER_ERROR,

        StartJobError::RuntimeStartFailed(_) => StatusCode::INTERNAL_SERVER_ERROR,

        StartJobError::GetPidFailed(_) => StatusCode::INTERNAL_SERVER_ERROR,

        StartJobError::ResourceStartFailed(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };

    Err((status, Json(response)))
}