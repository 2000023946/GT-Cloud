use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::{
    applications::get_job_logs::{
        get_job_logs_request::GetJobLogsRequest,
        get_job_logs_response::{GetJobLogsError, GetJobLogsResponse},
    },
    handlers::handler_state::HandlerState,
};

#[axum::debug_handler]
pub async fn get_logs_handler(
    State(state): State<HandlerState>,
    Path(job_id): Path<String>,
) -> Result<Json<GetJobLogsResponse>, (StatusCode, Json<GetJobLogsResponse>)> {
    let request = GetJobLogsRequest { job_id };

    let response = state.app.get_job_logs(request);

    if !response.is_error {
        return Ok(Json(response));
    }

    let status = match response.error.as_ref().unwrap() {
        GetJobLogsError::DirectoryCreationFailed(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
        GetJobLogsError::StderrRetrievalFailed(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
        GetJobLogsError::StdoutRetrievalFailed(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    };

    Err((status, Json(response)))
}