
mod app;
mod applications;
mod bootstrap;
mod handlers;
mod domain;
mod infrastructure;
mod ports;
mod main_test;

use std::{io, net::SocketAddr, sync::Arc};

use axum::{routing::{delete, get, post}, Router};

use app::app::App;
use handlers::{
    handler_state::HandlerState,
    start_job::start_job_handler::start_job_handler,
    get_job_resources::get_job_resources_handler::get_job_resources_handler,
    get_jobs::get_jobs_handler::get_jobs_handler,
    get_logs::get_logs_handler::get_logs_handler,
    stop_job::stop_job_handler::stop_job_handler,
};

use crate::app::i_app::IApp;


pub fn create_router(state: HandlerState) -> Router {
    Router::new()
        .route("/start_job", post(start_job_handler))
        .route("/delete_job/{job_id}", delete(stop_job_handler))
        .route("/job_resources/{job_id}", get(get_job_resources_handler))
        .route("/jobs", get(get_jobs_handler))
        .route("/job_logs/{job_id}", get(get_logs_handler))
        .route("/reset", delete(handlers::reset::reset_handler::reset_handler))
        .with_state(state)
}

/// Constructs the real application and its dependencies.
pub fn create_application_state() -> HandlerState {
    create_application_state_with(Arc::new(App::new()))
}

/// Constructs application state using injected dependencies.
pub fn create_application_state_with(app: Arc<dyn IApp>) -> HandlerState {
    HandlerState { app }
}

/// Binds a TCP listener to the supplied address.
pub async fn bind_listener(
    address: SocketAddr,
) -> io::Result<tokio::net::TcpListener> {
    tokio::net::TcpListener::bind(address).await
}

/// Initializes the application and binds its listener.
pub async fn initialize_application(
    address: SocketAddr,
) -> io::Result<(tokio::net::TcpListener, HandlerState)> {
    initialize_application_with(address, Arc::new(App::new())).await
}

/// Initializes the application using injected dependencies.
pub async fn initialize_application_with(
    address: SocketAddr,
    app: Arc<dyn IApp>,
) -> io::Result<(tokio::net::TcpListener, HandlerState)> {
    let listener = bind_listener(address).await?;
    let state = create_application_state_with(app);

    Ok((listener, state))
}

/// Starts the HTTP server with injected dependencies.
pub async fn start_server(
    listener: tokio::net::TcpListener,
    state: HandlerState,
) {
    let router = create_router(state);
    axum::serve(listener, router).await.unwrap();
}

/// Starts the application using injected dependencies.
pub async fn start_application_with(
    listener: tokio::net::TcpListener,
    state: HandlerState,
) {
    start_server(listener, state).await;
}

/// Initializes the real application and starts the server.
pub async fn start_application() {
    let address: SocketAddr = "0.0.0.0:8080".parse().unwrap();

    let (listener, state) = initialize_application(address)
        .await
        .unwrap();

    start_application_with(listener, state).await;
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    start_application().await;
}
