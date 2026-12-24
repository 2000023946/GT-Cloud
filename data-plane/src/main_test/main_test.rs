use std::sync::Arc;

use crate::{
    app::{
        i_app::IApp,
        mock_app::{MockApp, MockResponse},
    },
    bind_listener,
    create_application_state_with,
    initialize_application_with,
};

fn create_test_app() -> Arc<dyn IApp> {
    Arc::new(MockApp::new(MockResponse::Success))
}

#[test]
fn create_application_state_with_uses_injected_app() {
    let app = create_test_app();

    let state = create_application_state_with(app.clone());

    assert!(Arc::ptr_eq(&state.app, &app));
}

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