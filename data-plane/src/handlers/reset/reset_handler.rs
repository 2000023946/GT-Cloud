use axum::{
    extract::State,
    http::StatusCode,
};

use crate::handlers::handler_state::HandlerState;

pub async fn reset_handler(
    State(state): State<HandlerState>,
) -> Result<StatusCode, (StatusCode, String)> {

    println!("\n========== RESET HANDLER ==========");
    println!("[ResetHandler] Reset request received.");

    println!("[ResetHandler] Calling application...");

    match state.app.reset() {
        Ok(()) => {
            println!("[ResetHandler] System reset successfully.");
            println!("[ResetHandler] Returning HTTP 204.");

            Ok(StatusCode::NO_CONTENT)
        }

        Err(error) => {
            println!("[ResetHandler] System reset failed: {}", error);
            println!("[ResetHandler] Returning HTTP 500.");

            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                error,
            ))
        }
    }
}