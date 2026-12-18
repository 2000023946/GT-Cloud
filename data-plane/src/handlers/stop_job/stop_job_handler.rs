use axum::{
    extract::{Path, State},
    Json,
};

use crate::applications::stop_job::stop_job_request::StopJobRequest;
use crate::applications::stop_job::stop_job_response::StopJobResponse;
use crate::handlers::handler_state::HandlerState;

pub async fn stop_job_handler(
    State(state): State<HandlerState>,
    Path(job_id): Path<String>,
) -> Json<StopJobResponse> {
    let request = StopJobRequest { job_id };

    let response = state.app.stop_job(request);

    Json(response)
}