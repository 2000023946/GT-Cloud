use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::{
    applications::get_job_resources::{
        get_job_resources_request::GetJobResourcesRequest,
        get_job_resources_response::{
            GetJobResourcesError,
            GetJobResourcesResponse,
        },
    },
    handlers::handler_state::HandlerState,
};

#[axum::debug_handler]
pub async fn get_job_resources_handler(
    State(state): State<HandlerState>,
    Path(job_id): Path<String>,
) -> Result<
    Json<GetJobResourcesResponse>,
    (StatusCode, Json<GetJobResourcesResponse>),
> {
    let request = GetJobResourcesRequest { job_id };

    let response = state.app.get_job_resources(request);

    if !response.is_error {
        return Ok(Json(response));
    }

    let status = match response.error.as_ref().unwrap() {
        GetJobResourcesError::CpuRetrievalFailed(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
        GetJobResourcesError::MemoryRetrievalFailed(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    };

    Err((status, Json(response)))
}