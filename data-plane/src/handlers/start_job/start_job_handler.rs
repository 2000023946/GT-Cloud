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

    println!("\n========== START JOB HANDLER ==========");
    println!("[StartJobHandler] Request received.");
    println!("[StartJobHandler] Calling application...");

    let response = state.app.start_job(request);

    println!("[StartJobHandler] Application returned.");
    println!("[StartJobHandler] IsError: {}", response.is_error);
    println!("[StartJobHandler] Message: {}", response.message);

    if !response.is_error {
        println!("[StartJobHandler] Job started successfully.");
        println!("[StartJobHandler] Returning HTTP 200.");
        return Ok(Json(response));
    }

    println!("[StartJobHandler] Job startup failed.");

    let status = match response.error.as_ref().unwrap() {
        StartJobError::JobCreationFailed(error) => {
            println!("[StartJobHandler] JobCreationFailed: {:?}", error);
            StatusCode::BAD_REQUEST
        }

        StartJobError::CodeRepositoryFailed(error) => {
            println!("[StartJobHandler] CodeRepositoryFailed: {:?}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        }

        StartJobError::ResourceConfigurationFailed(error) => {
            println!("[StartJobHandler] ResourceConfigurationFailed: {:?}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        }

        StartJobError::RuntimeConfigurationFailed(error) => {
            println!("[StartJobHandler] RuntimeConfigurationFailed: {:?}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        }

        StartJobError::RuntimeStartFailed(error) => {
            println!("[StartJobHandler] RuntimeStartFailed: {:?}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        }

        StartJobError::GetPidFailed(error) => {
            println!("[StartJobHandler] GetPidFailed: {:?}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        }

        StartJobError::ResourceStartFailed(error) => {
            println!("[StartJobHandler] ResourceStartFailed: {:?}", error);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    };

    println!("[StartJobHandler] Returning HTTP {}.", status.as_u16());

    Err((status, Json(response)))
}