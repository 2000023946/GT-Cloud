
use std::{
    io,
    sync::Arc,
};

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{
    app::{
        i_app::IApp,
        mock_app::{MockApp, MockResponse},
    },
    bind_listener,
    create_application_state,
    create_application_state_with,
    create_router,
    initialize_application,
    initialize_application_with,
    start_application_with,
};

fn create_test_app() -> Arc<dyn IApp> {
    Arc::new(MockApp::new(MockResponse::Success))
}

// Sends an HTTP request and returns its status code.
async fn send_request(
    address: std::net::SocketAddr,
    method: &str,
    path: &str,
    body: &str,
) -> u16 {
    let mut stream = tokio::net::TcpStream::connect(address)
        .await
        .unwrap();

    let request = format!(
        "{method} {path} HTTP/1.1\r\n\
         Host: localhost\r\n\
         Content-Type: application/json\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n\
         {body}",
        body.len()
    );

    stream.write_all(request.as_bytes()).await.unwrap();

    let mut response = Vec::new();
    stream.read_to_end(&mut response).await.unwrap();

    let response = String::from_utf8(response).unwrap();

    response
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap()
}

// --------------------------------------------------
// Application state tests
// --------------------------------------------------

#[test]
fn create_application_state_creates_real_app() {
    let state = create_application_state();

    assert_eq!(Arc::strong_count(&state.app), 1);
}

#[test]
fn create_application_state_with_uses_injected_app() {
    let app = create_test_app();

    let state = create_application_state_with(app.clone());

    assert!(Arc::ptr_eq(&state.app, &app));
}

// --------------------------------------------------
// Listener tests
// --------------------------------------------------

#[tokio::test]
async fn bind_listener_binds_to_requested_address() {
    let address = "127.0.0.1:0".parse().unwrap();

    let listener = bind_listener(address).await.unwrap();

    let bound_address = listener.local_addr().unwrap();

    assert_eq!(bound_address.ip().to_string(), "127.0.0.1");
    assert_ne!(bound_address.port(), 0);
}

#[tokio::test]
async fn bind_listener_returns_error_when_address_is_occupied() {
    let reserved =
        tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap();

    let address = reserved.local_addr().unwrap();

    let result = bind_listener(address).await;

    assert!(result.is_err());
}

// --------------------------------------------------
// Initialization tests
// --------------------------------------------------

#[tokio::test]
async fn initialize_application_creates_listener_and_state() {
    let address = "127.0.0.1:0".parse().unwrap();

    let (listener, state) =
        initialize_application(address).await.unwrap();

    assert!(listener.local_addr().is_ok());
    assert_eq!(Arc::strong_count(&state.app), 1);
}

#[tokio::test]
async fn initialize_application_with_creates_listener_and_state() {
    let app = create_test_app();
    let address = "127.0.0.1:0".parse().unwrap();

    let (listener, state) =
        initialize_application_with(address, app.clone())
            .await
            .unwrap();

    assert!(listener.local_addr().is_ok());
    assert!(Arc::ptr_eq(&state.app, &app));
}

#[tokio::test]
async fn initialize_application_with_returns_error_when_binding_fails() {
    let reserved =
        tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap();

    let address = reserved.local_addr().unwrap();

    let result =
        initialize_application_with(address, create_test_app()).await;

    assert!(result.is_err());
}

// --------------------------------------------------
// Router tests
// --------------------------------------------------

#[tokio::test]
async fn router_registers_all_five_application_routes() {
    let address = "127.0.0.1:0".parse().unwrap();

    let listener = bind_listener(address).await.unwrap();
    let server_address = listener.local_addr().unwrap();

    let state = create_application_state_with(create_test_app());

    let server = tokio::spawn(async move {
        axum::serve(listener, create_router(state))
            .await
            .unwrap();
    });

    // Start job: malformed JSON should be rejected by the handler's
    // request extractor, not by a missing route.
    let start_status = send_request(
        server_address,
        "POST",
        "/start_job",
        "{",
    )
    .await;

    assert_ne!(
        start_status,
        404,
        "Start job route was not registered"
    );

    // Get jobs
    let jobs_status = send_request(
        server_address,
        "GET",
        "/jobs",
        "",
    )
    .await;

    assert_ne!(
        jobs_status,
        404,
        "Get jobs route was not registered"
    );

    // Get job resources
    let resources_status = send_request(
        server_address,
        "GET",
        "/job_resources/job-1",
        "",
    )
    .await;

    assert_ne!(
        resources_status,
        404,
        "Get job resources route was not registered"
    );

    // Get job logs
    let logs_status = send_request(
        server_address,
        "GET",
        "/job_logs/job-1",
        "",
    )
    .await;

    assert_ne!(
        logs_status,
        404,
        "Get job logs route was not registered"
    );

    // Stop job
    let stop_status = send_request(
        server_address,
        "DELETE",
        "/delete_job/job-1",
        "",
    )
    .await;

    assert_ne!(
        stop_status,
        404,
        "Stop job route was not registered"
    );

    server.abort();
}

#[tokio::test]
async fn router_returns_not_found_for_unknown_route() {
    let address = "127.0.0.1:0".parse().unwrap();

    let listener = bind_listener(address).await.unwrap();
    let server_address = listener.local_addr().unwrap();

    let state = create_application_state_with(create_test_app());

    let server = tokio::spawn(async move {
        axum::serve(listener, create_router(state))
            .await
            .unwrap();
    });

    let status = send_request(
        server_address,
        "GET",
        "/unknown_route",
        "",
    )
    .await;

    server.abort();

    assert_eq!(status, 404);
}

// --------------------------------------------------
// Server lifecycle tests
// --------------------------------------------------

#[tokio::test]
async fn start_application_with_accepts_http_requests() {
    let address = "127.0.0.1:0".parse().unwrap();

    let listener = bind_listener(address).await.unwrap();
    let server_address = listener.local_addr().unwrap();

    let state = create_application_state_with(create_test_app());

    let server = tokio::spawn(async move {
        start_application_with(listener, state).await;
    });

    let status = send_request(
        server_address,
        "GET",
        "/unknown_route",
        "",
    )
    .await;

    server.abort();

    assert_eq!(status, 404);
}

#[tokio::test]
async fn router_registers_reset_route() {
    let address = "127.0.0.1:0".parse().unwrap();

    let listener = bind_listener(address).await.unwrap();
    let server_address = listener.local_addr().unwrap();

    let state = create_application_state_with(create_test_app());

    let server = tokio::spawn(async move {
        axum::serve(listener, create_router(state))
            .await
            .unwrap();
    });

    let status = send_request(
        server_address,
        "DELETE",
        "/reset",
        "",
    )
    .await;

    server.abort();

    assert_eq!(
        status,
        204,
        "Reset route should be registered and return No Content"
    );
}