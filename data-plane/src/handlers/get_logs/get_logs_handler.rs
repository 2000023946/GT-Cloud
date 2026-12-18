use axum::{
    extract::{Path, State},
    Json,
};


use crate::{applications::{get_job_logs::{get_job_logs_request::GetJobLogsRequest, get_job_logs_response::GetJobLogsResponse}, get_job_resources::{get_job_resources_request::GetJobResourcesRequest, get_job_resources_response::GetJobResourcesResponse}}, handlers::handler_state::HandlerState};
#[axum::debug_handler]
pub async fn get_logs_handler(
    State(state): State<HandlerState>,
    Path(job_id): Path<String>,
) -> Json<GetJobLogsResponse> {
    let request = GetJobLogsRequest { job_id };

    let response = state.app.get_job_logs(request);

    Json(response)
}