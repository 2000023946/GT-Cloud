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

    println!("\n========== GET JOB LOGS HANDLER ==========");
    println!("[GetJobLogsHandler] Request received.");
    println!("[GetJobLogsHandler] Job ID: {}", job_id);

    let request = GetJobLogsRequest { job_id };

    println!("[GetJobLogsHandler] Calling application...");

    let response = state.app.get_job_logs(request);

    println!("[GetJobLogsHandler] Application returned.");
    println!("[GetJobLogsHandler] IsError: {}", response.is_error);
    println!("[GetJobLogsHandler] Message: {}", response.message);

    if !response.is_error {
        println!("[GetJobLogsHandler] Stdout length: {}", response.stdout.len());
        println!("[GetJobLogsHandler] Stderr length: {}", response.stderr.len());
        println!("[GetJobLogsHandler] Returning HTTP 200.");
        return Ok(Json(response));
    }

    println!("[GetJobLogsHandler] Failed to retrieve job logs.");

    let status = match response.error.as_ref().unwrap() {
        GetJobLogsError::DirectoryCreationFailed(error) => {
            println!("[GetJobLogsHandler] DirectoryCreationFailed: {:?}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        }

        GetJobLogsError::StderrRetrievalFailed(error) => {
            println!("[GetJobLogsHandler] StderrRetrievalFailed: {:?}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        }

        GetJobLogsError::StdoutRetrievalFailed(error) => {
            println!("[GetJobLogsHandler] StdoutRetrievalFailed: {:?}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    };

    println!("[GetJobLogsHandler] Returning HTTP {}.", status.as_u16());

    Err((status, Json(response)))
}