
use std::{
    net::{SocketAddr, TcpListener as StdTcpListener},
    sync::{Arc, Mutex},
};

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
};
use reqwest::Client;
use tower::ServiceExt;

use crate::{
    app::i_app::IApp, applications::{
        get_job_logs::{
            get_job_logs_request::GetJobLogsRequest,
            get_job_logs_response::GetJobLogsResponse,
        },
        get_job_resources::{
            get_job_resources_request::GetJobResourcesRequest,
            get_job_resources_response::GetJobResourcesResponse,
        },
        get_jobs::get_jobs_response::GetJobsResponse,
        start_job::{
            start_job_request::StartJobRequest,
            start_job_response::StartJobResponse,
        },
        stop_job::{
            stop_job_request::StopJobRequest,
            stop_job_response::StopJobResponse,
        },
    }, bind_listener, create_application_state_with, create_router, handlers::handler_state::HandlerState, initialize_application_with, start_application_with, start_server,
};

// --------------------------------------------------
// Mock Application
// --------------------------------------------------

struct MockApp {
    received_start_job: Mutex<Option<String>>,
    received_stop_job: Mutex<Option<String>>,
    received_resources: Mutex<Option<String>>,
    received_logs: Mutex<Option<String>>,
    received_get_jobs: Mutex<bool>,
    jobs_response: GetJobsResponse,
}

impl MockApp {
    fn new() -> Self {
        Self::with_jobs_response(GetJobsResponse::success(vec![]))
    }

    fn with_jobs_response(response: GetJobsResponse) -> Self {
        Self {
            received_start_job: Mutex::new(None),
            received_stop_job: Mutex::new(None),
            received_resources: Mutex::new(None),
            received_logs: Mutex::new(None),
            received_get_jobs: Mutex::new(false),
            jobs_response: response,
        }
    }
}

impl IApp for MockApp {
    fn start_job(&self, request: StartJobRequest) -> StartJobResponse {
        *self.received_start_job.lock().unwrap() = Some(request.name);

        StartJobResponse::create_success(
            "Job started successfully".to_string(),
        )
    }

    fn stop_job(&self, request: StopJobRequest) -> StopJobResponse {
        *self.received_stop_job.lock().unwrap() = Some(request.job_id);

        StopJobResponse::success()
    }

    fn get_jobs(&self) -> GetJobsResponse {
        *self.received_get_jobs.lock().unwrap() = true;

        GetJobsResponse {
            jobs: self.jobs_response.jobs.clone(),
            is_error: self.jobs_response.is_error,
            message: self.jobs_response.message.clone(),
        }
    }

    fn get_job_logs(
        &self,
        request: GetJobLogsRequest,
    ) -> GetJobLogsResponse {
        *self.received_logs.lock().unwrap() = Some(request.job_id);

        GetJobLogsResponse::success(
            "stdout test content".to_string(),
            "stderr test content".to_string(),
        )
    }

    fn get_job_resources(
        &self,
        request: GetJobResourcesRequest,
    ) -> GetJobResourcesResponse {
        *self.received_resources.lock().unwrap() = Some(request.job_id);

        GetJobResourcesResponse::success(50.0, 1024.0)
    }
}

// --------------------------------------------------
// Test Helpers
// --------------------------------------------------

fn create_test_state(mock: &Arc<MockApp>) -> HandlerState {
    HandlerState {
        app: mock.clone(),
    }
}

fn create_test_request() -> serde_json::Value {
    serde_json::json!({
        "id": "job-1",
        "name": "test-job",
        "cpu": 2.0,
        "memory": 1024.0,
        "path": "/tmp/test",
        "file": [1, 2, 3],
        "command": "cargo run"
    })
}

fn assert_received(received: &Mutex<Option<String>>, expected: &str) {
    assert_eq!(
        received.lock().unwrap().as_deref(),
        Some(expected)
    );
}

async fn create_listener() -> tokio::net::TcpListener {
    bind_listener("127.0.0.1:0".parse().unwrap())
        .await
        .unwrap()
}

async fn send_start_job(address: SocketAddr) -> reqwest::Response {
    Client::new()
        .post(format!("http://{address}/start_job"))
        .header("content-type", "application/json")
        .body(create_test_request().to_string())
        .send()
        .await
        .unwrap()
}

async fn send_stop_job(
    address: SocketAddr,
    job_id: &str,
) -> reqwest::Response {
    Client::new()
        .delete(format!("http://{address}/delete_job/{job_id}"))
        .send()
        .await
        .unwrap()
}

async fn send_get_resources(
    address: SocketAddr,
    job_id: &str,
) -> reqwest::Response {
    Client::new()
        .get(format!("http://{address}/job_resources/{job_id}"))
        .send()
        .await
        .unwrap()
}

async fn send_get_jobs(address: SocketAddr) -> reqwest::Response {
    Client::new()
        .get(format!("http://{address}/job_logs/"))
        .send()
        .await
        .unwrap()
}

async fn send_get_logs(
    address: SocketAddr,
    job_id: &str,
) -> reqwest::Response {
    Client::new()
        .get(format!("http://{address}/get_logs/{job_id}"))
        .send()
        .await
        .unwrap()
}

// --------------------------------------------------
// Test 1: Listener Binding
// --------------------------------------------------

#[tokio::test]
async fn bind_listener_binds_to_requested_address() {
    let listener = create_listener().await;

    let address = listener.local_addr().unwrap();

    assert_eq!(address.ip().to_string(), "127.0.0.1");
    assert_ne!(address.port(), 0);
}

#[tokio::test]
async fn bind_listener_returns_error_when_address_is_unavailable() {
    let reserved = StdTcpListener::bind("127.0.0.1:0").unwrap();
    let address = reserved.local_addr().unwrap();

    let result = bind_listener(address).await;

    assert!(result.is_err());
}

// --------------------------------------------------
// Test 2: Router - Start Job
// --------------------------------------------------

#[tokio::test]
async fn create_router_registers_start_job_endpoint() {
    let mock = Arc::new(MockApp::new());
    let router = create_router(create_test_state(&mock));

    let request = Request::builder()
        .method("POST")
        .uri("/start_job")
        .header("content-type", "application/json")
        .body(Body::from(create_test_request().to_string()))
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_received(&mock.received_start_job, "test-job");
}

// --------------------------------------------------
// Test 3: Router - Stop Job
// --------------------------------------------------

#[tokio::test]
async fn create_router_registers_stop_job_endpoint() {
    let mock = Arc::new(MockApp::new());
    let router = create_router(create_test_state(&mock));

    let request = Request::builder()
        .method("DELETE")
        .uri("/delete_job/job-123")
        .body(Body::empty())
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_received(&mock.received_stop_job, "job-123");
}

// --------------------------------------------------
// Test 4: Router - Get Resources
// --------------------------------------------------

#[tokio::test]
async fn create_router_registers_get_resources_endpoint() {
    let mock = Arc::new(MockApp::new());
    let router = create_router(create_test_state(&mock));

    let request = Request::builder()
        .method("GET")
        .uri("/job_resources/job-123")
        .body(Body::empty())
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let result: GetJobResourcesResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(result.cpu_usage, 50.0);
    assert_eq!(result.memory_usage, 1024.0);
    assert!(!result.is_error);

    assert_received(&mock.received_resources, "job-123");
}

// --------------------------------------------------
// Test 5: Router - Get Jobs Success
// --------------------------------------------------

#[tokio::test]
async fn create_router_registers_get_jobs_endpoint() {
    let expected = vec![
        "job-1".to_string(),
        "job-2".to_string(),
    ];

    let mock = Arc::new(MockApp::with_jobs_response(
        GetJobsResponse::success(expected.clone()),
    ));

    let router = create_router(create_test_state(&mock));

    let request = Request::builder()
        .method("GET")
        .uri("/job_logs/")
        .body(Body::empty())
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let result: GetJobsResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(result.jobs, expected);
    assert!(!result.is_error);
    assert_eq!(result.message, "");

    assert!(*mock.received_get_jobs.lock().unwrap());
}

// --------------------------------------------------
// Test 6: Router - Get Jobs Error
// --------------------------------------------------

#[tokio::test]
async fn create_router_returns_get_jobs_error() {
    let message = "Failed to retrieve jobs".to_string();

    let mock = Arc::new(MockApp::with_jobs_response(
        GetJobsResponse::error(message.clone()),
    ));

    let router = create_router(create_test_state(&mock));

    let request = Request::builder()
        .method("GET")
        .uri("/job_logs/")
        .body(Body::empty())
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let result: GetJobsResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(result.is_error);
    assert!(result.jobs.is_empty());
    assert_eq!(result.message, message);
}

// --------------------------------------------------
// Test 7: Router - Get Logs
// --------------------------------------------------

#[tokio::test]
async fn create_router_registers_get_logs_endpoint() {
    let mock = Arc::new(MockApp::new());
    let router = create_router(create_test_state(&mock));

    let request = Request::builder()
        .method("GET")
        .uri("/get_logs/job-123")
        .body(Body::empty())
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let result: GetJobLogsResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(!result.is_error);
    assert_eq!(result.stdout, "stdout test content");
    assert_eq!(result.stderr, "stderr test content");
    assert_eq!(result.message, "");

    assert_received(&mock.received_logs, "job-123");
}

// --------------------------------------------------
// Test 8: start_server - Start Job
// --------------------------------------------------

#[tokio::test]
async fn start_server_accepts_http_requests() {
    let mock = Arc::new(MockApp::new());
    let state = create_test_state(&mock);

    let listener = create_listener().await;
    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_server(listener, state).await;
    });

    let response = send_start_job(address).await;

    assert_eq!(response.status(), StatusCode::OK);

    let result: StartJobResponse =
        response.json().await.unwrap();

    assert!(!result.is_error);
    assert_eq!(result.message, "Job started successfully");

    assert_received(&mock.received_start_job, "test-job");

    server.abort();
}

// --------------------------------------------------
// Test 9: start_application_with
// --------------------------------------------------

#[tokio::test]
async fn start_application_with_starts_server() {
    let mock = Arc::new(MockApp::new());
    let state = create_test_state(&mock);

    let listener = create_listener().await;
    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_application_with(listener, state).await;
    });

    let response = send_get_jobs(address).await;

    assert_eq!(response.status(), StatusCode::OK);

    let result: GetJobsResponse =
        response.json().await.unwrap();

    assert!(!result.is_error);
    assert!(*mock.received_get_jobs.lock().unwrap());

    server.abort();
}

// --------------------------------------------------
// Test 10: start_server - Stop Job
// --------------------------------------------------

#[tokio::test]
async fn start_server_accepts_delete_requests() {
    let mock = Arc::new(MockApp::new());
    let state = create_test_state(&mock);

    let listener = create_listener().await;
    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_server(listener, state).await;
    });

    let response = send_stop_job(address, "job-456").await;

    assert_eq!(response.status(), StatusCode::OK);

    let result: StopJobResponse =
        response.json().await.unwrap();

    assert!(!result.is_error);
    assert!(result.is_success);

    assert_received(&mock.received_stop_job, "job-456");

    server.abort();
}

// --------------------------------------------------
// Test 11: start_server - Get Resources
// --------------------------------------------------

#[tokio::test]
async fn start_server_accepts_get_resources_requests() {
    let mock = Arc::new(MockApp::new());
    let state = create_test_state(&mock);

    let listener = create_listener().await;
    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_server(listener, state).await;
    });

    let response = send_get_resources(address, "job-456").await;

    assert_eq!(response.status(), StatusCode::OK);

    let result: GetJobResourcesResponse =
        response.json().await.unwrap();

    assert_eq!(result.cpu_usage, 50.0);
    assert_eq!(result.memory_usage, 1024.0);
    assert!(!result.is_error);

    assert_received(&mock.received_resources, "job-456");

    server.abort();
}

// --------------------------------------------------
// Test 12: start_server - Get Logs
// --------------------------------------------------

#[tokio::test]
async fn start_server_accepts_get_logs_requests() {
    let mock = Arc::new(MockApp::new());
    let state = create_test_state(&mock);

    let listener = create_listener().await;
    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_server(listener, state).await;
    });

    let response = send_get_logs(address, "job-789").await;

    assert_eq!(response.status(), StatusCode::OK);

    let result: GetJobLogsResponse =
        response.json().await.unwrap();

    assert!(!result.is_error);
    assert_eq!(result.stdout, "stdout test content");
    assert_eq!(result.stderr, "stderr test content");

    assert_received(&mock.received_logs, "job-789");

    server.abort();
}


#[test]
fn create_application_state_with_uses_mock_app() {
    let mock = Arc::new(MockApp::new());
    let app: Arc<dyn IApp> = mock.clone();

    let state = create_application_state_with(app.clone());

    assert!(Arc::ptr_eq(&state.app, &app));
}

#[tokio::test]
async fn initialize_application_with_creates_state_and_binds_listener() {
    let mock = Arc::new(MockApp::new());
    let app: Arc<dyn IApp> = mock.clone();

    let address = "127.0.0.1:0".parse().unwrap();

    let (listener, state) =
        initialize_application_with(address, app.clone())
            .await
            .unwrap();

    assert!(Arc::ptr_eq(&state.app, &app));
    assert!(listener.local_addr().is_ok());
}

#[tokio::test]
async fn initialize_application_with_returns_binding_error() {
    let occupied_listener =
        tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .unwrap();

    let address = occupied_listener.local_addr().unwrap();

    let mock = Arc::new(MockApp::new());
    let app: Arc<dyn IApp> = mock;

    let result = initialize_application_with(address, app).await;

    assert!(result.is_err());
}