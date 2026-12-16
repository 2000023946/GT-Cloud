
use std::sync::{Arc, Mutex};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use reqwest::Client;
use tower::ServiceExt;

use crate::{
    app::i_app::IApp,
    applications::{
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
    },
    create_router,
    handlers::handler_state::HandlerState,
    start_application_with,
    start_server,
};

// --------------------------------------------------
// Mock Application
// --------------------------------------------------

struct MockApp {
    received_request: Mutex<Option<String>>,
    received_stop_job_id: Mutex<Option<String>>,
    received_resource_job_id: Mutex<Option<String>>,
    received_get_jobs: Mutex<bool>,
    jobs_response: GetJobsResponse,
}

impl MockApp {
    fn new() -> Self {
        Self::with_jobs_response(
            GetJobsResponse::success(vec![]),
        )
    }

    fn with_jobs_response(
        jobs_response: GetJobsResponse,
    ) -> Self {
        Self {
            received_request: Mutex::new(None),
            received_stop_job_id: Mutex::new(None),
            received_resource_job_id: Mutex::new(None),
            received_get_jobs: Mutex::new(false),
            jobs_response,
        }
    }
}

impl IApp for MockApp {
    fn start_job(
        &self,
        request: StartJobRequest,
    ) -> StartJobResponse {
        *self.received_request.lock().unwrap() =
            Some(request.name.clone());

        StartJobResponse::create_success(
            "Job started successfully".to_string(),
        )
    }

    fn stop_job(
        &self,
        request: StopJobRequest,
    ) -> StopJobResponse {
        *self.received_stop_job_id.lock().unwrap() =
            Some(request.job_id);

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
        _: GetJobLogsRequest,
    ) -> GetJobLogsResponse {
        unimplemented!()
    }

    fn get_job_resources(
        &self,
        request: GetJobResourcesRequest,
    ) -> GetJobResourcesResponse {
        *self.received_resource_job_id.lock().unwrap() =
            Some(request.job_id);

        GetJobResourcesResponse::success(50.0, 1024.0)
    }
}

// --------------------------------------------------
// Test Helpers
// --------------------------------------------------

fn create_test_state(
    mock_app: &Arc<MockApp>,
) -> HandlerState {
    HandlerState {
        app: mock_app.clone(),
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

async fn send_start_job_request(
    address: std::net::SocketAddr,
) -> reqwest::Response {
    Client::new()
        .post(format!("http://{address}/start_job"))
        .json(&create_test_request())
        .send()
        .await
        .unwrap()
}

async fn send_stop_job_request(
    address: std::net::SocketAddr,
    job_id: &str,
) -> reqwest::Response {
    Client::new()
        .delete(format!(
            "http://{address}/delete_job/{job_id}"
        ))
        .send()
        .await
        .unwrap()
}

async fn send_get_job_resources_request(
    address: std::net::SocketAddr,
    job_id: &str,
) -> reqwest::Response {
    Client::new()
        .get(format!(
            "http://{address}/job_resources/{job_id}"
        ))
        .send()
        .await
        .unwrap()
}

async fn send_get_jobs_request(
    address: std::net::SocketAddr,
) -> reqwest::Response {
    Client::new()
        .get(format!("http://{address}/job_logs/"))
        .send()
        .await
        .unwrap()
}

// --------------------------------------------------
// Mock Assertions
// --------------------------------------------------

fn assert_mock_received_request(
    mock_app: &MockApp,
) {
    let received = mock_app.received_request.lock().unwrap();

    assert_eq!(
        received.as_deref(),
        Some("test-job")
    );
}

fn assert_mock_received_stop_job_id(
    mock_app: &MockApp,
    expected_job_id: &str,
) {
    let received = mock_app.received_stop_job_id.lock().unwrap();

    assert_eq!(
        received.as_deref(),
        Some(expected_job_id)
    );
}

fn assert_mock_received_resource_job_id(
    mock_app: &MockApp,
    expected_job_id: &str,
) {
    let received = mock_app
        .received_resource_job_id
        .lock()
        .unwrap();

    assert_eq!(
        received.as_deref(),
        Some(expected_job_id)
    );
}

fn assert_mock_received_get_jobs(
    mock_app: &MockApp,
) {
    assert!(
        *mock_app.received_get_jobs.lock().unwrap()
    );
}

// --------------------------------------------------
// Test 1: create_router() - Start Job
// --------------------------------------------------

#[tokio::test]
async fn create_router_registers_start_job_endpoint() {
    let mock_app = Arc::new(MockApp::new());
    let state = create_test_state(&mock_app);

    let router = create_router(state);

    let request = Request::builder()
        .method("POST")
        .uri("/start_job")
        .header("content-type", "application/json")
        .body(Body::from(create_test_request().to_string()))
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    assert_mock_received_request(&mock_app);
}

// --------------------------------------------------
// Test 2: start_server() - Start Job
// --------------------------------------------------

#[tokio::test]
async fn start_server_accepts_http_requests() {
    let mock_app = Arc::new(MockApp::new());
    let state = create_test_state(&mock_app);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:0",
    )
    .await
    .unwrap();

    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_server(listener, state).await;
    });

    let response = send_start_job_request(address).await;

    assert_eq!(response.status(), StatusCode::OK);

    let response_body: StartJobResponse =
        response.json().await.unwrap();

    assert!(!response_body.is_error);

    assert_eq!(
        response_body.message,
        "Job started successfully"
    );

    assert_mock_received_request(&mock_app);

    server.abort();
}

// --------------------------------------------------
// Test 3: start_application_with() - Start Job
// --------------------------------------------------

#[tokio::test]
async fn start_application_with_starts_server_and_handles_requests() {
    let mock_app = Arc::new(MockApp::new());
    let state = create_test_state(&mock_app);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:0",
    )
    .await
    .unwrap();

    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_application_with(listener, state).await;
    });

    let response = send_start_job_request(address).await;

    assert_eq!(response.status(), StatusCode::OK);

    let response_body: StartJobResponse =
        response.json().await.unwrap();

    assert!(!response_body.is_error);

    assert_eq!(
        response_body.message,
        "Job started successfully"
    );

    assert_mock_received_request(&mock_app);

    server.abort();
}

// --------------------------------------------------
// Test 4: create_router() - Stop Job
// --------------------------------------------------

#[tokio::test]
async fn create_router_registers_stop_job_endpoint() {
    let mock_app = Arc::new(MockApp::new());
    let state = create_test_state(&mock_app);

    let router = create_router(state);

    let request = Request::builder()
        .method("DELETE")
        .uri("/delete_job/job-123")
        .body(Body::empty())
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    assert_mock_received_stop_job_id(
        &mock_app,
        "job-123",
    );
}

// --------------------------------------------------
// Test 5: start_server() - Stop Job
// --------------------------------------------------

#[tokio::test]
async fn start_server_accepts_delete_requests() {
    let mock_app = Arc::new(MockApp::new());
    let state = create_test_state(&mock_app);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:0",
    )
    .await
    .unwrap();

    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_server(listener, state).await;
    });

    let response = send_stop_job_request(
        address,
        "job-456",
    ).await;

    assert_eq!(response.status(), StatusCode::OK);

    let response_body: StopJobResponse =
        response.json().await.unwrap();

    assert!(!response_body.is_error);
    assert!(response_body.is_success);

    assert_mock_received_stop_job_id(
        &mock_app,
        "job-456",
    );

    server.abort();
}

// --------------------------------------------------
// Test 6: start_application_with() - Stop Job
// --------------------------------------------------

#[tokio::test]
async fn start_application_with_handles_delete_requests() {
    let mock_app = Arc::new(MockApp::new());
    let state = create_test_state(&mock_app);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:0",
    )
    .await
    .unwrap();

    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_application_with(listener, state).await;
    });

    let response = send_stop_job_request(
        address,
        "job-789",
    ).await;

    assert_eq!(response.status(), StatusCode::OK);

    let response_body: StopJobResponse =
        response.json().await.unwrap();

    assert!(!response_body.is_error);
    assert!(response_body.is_success);

    assert_mock_received_stop_job_id(
        &mock_app,
        "job-789",
    );

    server.abort();
}

// --------------------------------------------------
// Test 7: create_router() - Get Job Resources
// --------------------------------------------------

#[tokio::test]
async fn create_router_registers_get_job_resources_endpoint() {
    let mock_app = Arc::new(MockApp::new());
    let state = create_test_state(&mock_app);

    let router = create_router(state);

    let request = Request::builder()
        .method("GET")
        .uri("/job_resources/job-123")
        .body(Body::empty())
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    assert_mock_received_resource_job_id(
        &mock_app,
        "job-123",
    );

    let body = axum::body::to_bytes(
        response.into_body(),
        usize::MAX,
    )
    .await
    .unwrap();

    let response_body: GetJobResourcesResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(response_body.cpu_usage, 50.0);
    assert_eq!(response_body.memory_usage, 1024.0);
    assert!(!response_body.is_error);
}

// --------------------------------------------------
// Test 8: start_server() - Get Job Resources
// --------------------------------------------------

#[tokio::test]
async fn start_server_accepts_get_job_resources_requests() {
    let mock_app = Arc::new(MockApp::new());
    let state = create_test_state(&mock_app);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:0",
    )
    .await
    .unwrap();

    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_server(listener, state).await;
    });

    let response = send_get_job_resources_request(
        address,
        "job-456",
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let response_body: GetJobResourcesResponse =
        response.json().await.unwrap();

    assert_eq!(response_body.cpu_usage, 50.0);
    assert_eq!(response_body.memory_usage, 1024.0);
    assert!(!response_body.is_error);

    assert_mock_received_resource_job_id(
        &mock_app,
        "job-456",
    );

    server.abort();
}

// --------------------------------------------------
// Test 9: start_application_with() - Get Job Resources
// --------------------------------------------------

#[tokio::test]
async fn start_application_with_handles_get_job_resources_requests() {
    let mock_app = Arc::new(MockApp::new());
    let state = create_test_state(&mock_app);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:0",
    )
    .await
    .unwrap();

    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_application_with(listener, state).await;
    });

    let response = send_get_job_resources_request(
        address,
        "job-789",
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);

    let response_body: GetJobResourcesResponse =
        response.json().await.unwrap();

    assert_eq!(response_body.cpu_usage, 50.0);
    assert_eq!(response_body.memory_usage, 1024.0);
    assert!(!response_body.is_error);

    assert_mock_received_resource_job_id(
        &mock_app,
        "job-789",
    );

    server.abort();
}

// --------------------------------------------------
// Test 10: create_router() - Get Jobs
// --------------------------------------------------

#[tokio::test]
async fn create_router_registers_get_jobs_endpoint() {
    let expected_jobs = vec![
        "job-1".to_string(),
        "job-2".to_string(),
    ];

    let mock_app = Arc::new(MockApp::with_jobs_response(
        GetJobsResponse::success(expected_jobs.clone()),
    ));

    let state = create_test_state(&mock_app);
    let router = create_router(state);

    let request = Request::builder()
        .method("GET")
        .uri("/job_logs/")
        .body(Body::empty())
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(
        response.into_body(),
        usize::MAX,
    )
    .await
    .unwrap();

    let response_body: GetJobsResponse =
        serde_json::from_slice(&body).unwrap();

    assert_eq!(response_body.jobs, expected_jobs);
    assert!(!response_body.is_error);
    assert_eq!(response_body.message, "");

    assert_mock_received_get_jobs(&mock_app);
}

// --------------------------------------------------
// Test 11: create_router() - Get Jobs Error
// --------------------------------------------------

#[tokio::test]
async fn create_router_returns_get_jobs_error() {
    let expected_message =
        "Failed to retrieve jobs".to_string();

    let mock_app = Arc::new(MockApp::with_jobs_response(
        GetJobsResponse::error(expected_message.clone()),
    ));

    let state = create_test_state(&mock_app);
    let router = create_router(state);

    let request = Request::builder()
        .method("GET")
        .uri("/job_logs/")
        .body(Body::empty())
        .unwrap();

    let response = router.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(
        response.into_body(),
        usize::MAX,
    )
    .await
    .unwrap();

    let response_body: GetJobsResponse =
        serde_json::from_slice(&body).unwrap();

    assert!(response_body.jobs.is_empty());
    assert!(response_body.is_error);
    assert_eq!(response_body.message, expected_message);

    assert_mock_received_get_jobs(&mock_app);
}

// --------------------------------------------------
// Test 12: start_server() - Get Jobs
// --------------------------------------------------

#[tokio::test]
async fn start_server_accepts_get_jobs_requests() {
    let expected_jobs = vec![
        "job-1".to_string(),
        "job-2".to_string(),
        "job-3".to_string(),
    ];

    let mock_app = Arc::new(MockApp::with_jobs_response(
        GetJobsResponse::success(expected_jobs.clone()),
    ));

    let state = create_test_state(&mock_app);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:0",
    )
    .await
    .unwrap();

    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_server(listener, state).await;
    });

    let response = send_get_jobs_request(address).await;

    assert_eq!(response.status(), StatusCode::OK);

    let response_body: GetJobsResponse =
        response.json().await.unwrap();

    assert_eq!(response_body.jobs, expected_jobs);
    assert!(!response_body.is_error);
    assert_eq!(response_body.message, "");

    assert_mock_received_get_jobs(&mock_app);

    server.abort();
}

// --------------------------------------------------
// Test 13: start_application_with() - Get Jobs
// --------------------------------------------------

#[tokio::test]
async fn start_application_with_handles_get_jobs_requests() {
    let expected_jobs = vec![
        "job-1".to_string(),
        "job-2".to_string(),
    ];

    let mock_app = Arc::new(MockApp::with_jobs_response(
        GetJobsResponse::success(expected_jobs.clone()),
    ));

    let state = create_test_state(&mock_app);

    let listener = tokio::net::TcpListener::bind(
        "127.0.0.1:0",
    )
    .await
    .unwrap();

    let address = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        start_application_with(listener, state).await;
    });

    let response = send_get_jobs_request(address).await;

    assert_eq!(response.status(), StatusCode::OK);

    let response_body: GetJobsResponse =
        response.json().await.unwrap();

    assert_eq!(response_body.jobs, expected_jobs);
    assert!(!response_body.is_error);
    assert_eq!(response_body.message, "");

    assert_mock_received_get_jobs(&mock_app);

    server.abort();
}
