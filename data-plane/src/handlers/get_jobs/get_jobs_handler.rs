use axum::{
    extract::{Path, State},
    Json,
};


use crate::{applications::get_jobs::get_jobs_response::GetJobsResponse, handlers::handler_state::HandlerState};

pub async fn get_jobs_handler(
    State(state): State<HandlerState>,
) -> Json<GetJobsResponse> {

    let response = state.app.get_jobs();

    Json(response)
}