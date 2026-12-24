use axum::{
    extract::State,
    http::StatusCode,
    Json,
};

use crate::{
    applications::get_jobs::get_jobs_response::{
        GetJobsError,
        GetJobsResponse,
    },
    handlers::handler_state::HandlerState,
};

pub async fn get_jobs_handler(
    State(state): State<HandlerState>,
) -> Result<Json<GetJobsResponse>, (StatusCode, Json<GetJobsResponse>)> {
    let response = state.app.get_jobs();

    if !response.is_error {
        return Ok(Json(response));
    }

    let status = match response.error.as_ref().unwrap() {
        GetJobsError::RuntimeRetrievalFailed(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    };

    Err((status, Json(response)))
}