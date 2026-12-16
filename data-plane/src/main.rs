
mod app;
mod applications;
mod bootstrap;
mod handlers;
mod domain;
mod infrastructure;
mod ports;
mod integrated_test;

use std::sync::Arc;

use axum::{Router, routing::{delete, post, get}};

use app::app::App;
use handlers::{
    handler_state::HandlerState,
    start_job::start_job_handler::start_job_handler,
};

use crate::handlers::{get_job_resources::get_job_resources_handler::get_job_resources_handler, get_jobs::get_jobs_handler::get_jobs_handler, stop_job::stop_job_handler::stop_job_handler};

pub fn create_router(state: HandlerState) -> Router {
    Router::new()
        .route("/start_job", post(start_job_handler))
        .route("/delete_job/{job_id}", delete(stop_job_handler))
        .route("/job_resources/{job_id}", get(get_job_resources_handler))
        .route("/job_logs/", get(get_jobs_handler))
        .with_state(state)
}

pub async fn start_server(
    listener: tokio::net::TcpListener,
    state: HandlerState,
) {
    let router = create_router(state);
    axum::serve(listener, router).await.unwrap();
}

/// Starts the server using injected dependencies.
/// This is the testable application startup function.
pub async fn start_application_with(
    listener: tokio::net::TcpListener,
    state: HandlerState,
) {
    start_server(listener, state).await;
}

/// Initializes the real application and starts the server.
pub async fn start_application() {
    let state = HandlerState {
        app: Arc::new(App::new()),
    };

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .unwrap();

    start_application_with(listener, state).await;
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    start_application().await;
}
