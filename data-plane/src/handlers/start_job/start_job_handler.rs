use axum::Json;
use axum::extract::State;

use crate::applications::start_job::start_job_request::StartJobRequest;
use crate::applications::start_job::start_job_response::StartJobResponse;
use crate::handlers::handler_state::HandlerState;

pub async fn start_job_handler(
    State(state): State<HandlerState>,
    Json(request): Json<StartJobRequest>,
) -> Json<StartJobResponse> 
{
    // Call your application layer using request
    let response = state.app.start_job(request);
    // Construct the response

    Json(response)
}