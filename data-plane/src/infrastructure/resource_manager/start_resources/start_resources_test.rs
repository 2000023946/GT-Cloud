use std::{collections::HashMap, sync::{Arc, Mutex}};

use crate::{
    domain::{
        app::App,
        job::{Job, JobStatus},
        resource::Resource,
    },
    infrastructure::resource_manager::{
        configure_resources::configure_resources::ConfigureResources,
        helpers::resource_path_manager::ResourcePathManager,
        start_resources::start_resources::StartResources,
        states::resource_manager_state::ResourceManagerState,
    },
    ports::{logger::Logger, metrics::Metrics},
};

type LogEntry = (String, HashMap<String, String>);

#[derive(Clone, Default)]
struct RecordingLogger {
    info_entries: Arc<Mutex<Vec<LogEntry>>>,
    error_entries: Arc<Mutex<Vec<LogEntry>>>,
}

impl Logger for RecordingLogger {
    fn info(&self, message: &str, fields: HashMap<String, String>) {
        self.info_entries
            .lock()
            .unwrap()
            .push((message.to_string(), fields));
    }

    fn error(&self, message: &str, fields: HashMap<String, String>) {
        self.error_entries
            .lock()
            .unwrap()
            .push((message.to_string(), fields));
    }
}

#[derive(Clone, Default)]
struct RecordingMetrics {
    increments: Arc<Mutex<Vec<(String, f64)>>>,
    observations: Arc<Mutex<Vec<(String, f64)>>>,
}

impl Metrics for RecordingMetrics {
    fn increment(&self, name: &str, value: f64) {
        self.increments
            .lock()
            .unwrap()
            .push((name.to_string(), value));
    }

    fn observe(&self, name: &str, value: f64) {
        self.observations
            .lock()
            .unwrap()
            .push((name.to_string(), value));
    }
}

fn make_starter(
    logger: RecordingLogger,
    metrics: RecordingMetrics,
) -> StartResources<RecordingLogger, RecordingMetrics> {
    StartResources { logger, metrics }
}

fn make_configurer() -> ConfigureResources<RecordingLogger, RecordingMetrics> {
    ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
        logger: Default::default(),
        metrics: Default::default(),
    }
}

fn make_job(id: &str) -> Job {
    Job {
        id: id.to_string(),
        app: App {
            id: "app-123".to_string(),
            code_path: "/code".to_string(),
            command: "python app.py".to_string(),
            environment: vec![],
        },
        name: "test-job".to_string(),
        status: JobStatus::Received,
        resources: Resource { cpu: 1, memory: 1024 },
        network: vec![],
    }
}

#[test]
fn start_records_pid_in_state() {
    let state = ResourceManagerState::default();
    make_configurer().configure(&state, make_job("job-123")).unwrap();

    let starter = make_starter(Default::default(), Default::default());
    let result = starter.start(&state, &make_job("job-123"), 42);

    assert!(result.is_ok());
    assert_eq!(state.get_allocation("job-123").unwrap().pid, Some(42));
}

#[test]
fn start_fails_when_configure_not_called() {
    let state = ResourceManagerState::default();
    let starter = make_starter(Default::default(), Default::default());

    let result = starter.start(&state, &make_job("job-999"), 1);

    assert!(result.is_err());
    assert!(result.unwrap_err().contains("job-999"));
}

#[test]
fn start_records_success_observability() {
    let logger = RecordingLogger::default();
    let metrics = RecordingMetrics::default();
    let state = ResourceManagerState::default();
    make_configurer().configure(&state, make_job("job-123")).unwrap();

    let starter = make_starter(logger.clone(), metrics.clone());
    starter.start(&state, &make_job("job-123"), 99).unwrap();

    let info_entries = logger.info_entries.lock().unwrap();
    assert_eq!(info_entries.len(), 1);
    assert_eq!(info_entries[0].0, "Resources started for job");
    assert_eq!(info_entries[0].1.get("job_id").unwrap(), "job-123");
    assert_eq!(info_entries[0].1.get("pid").unwrap(), "99");

    let increments = metrics.increments.lock().unwrap();
    assert!(increments.contains(&("resource.start.success".to_string(), 1.0)));
    assert!(!increments.iter().any(|(n, _)| n == "resource.start.failure"));

    let observations = metrics.observations.lock().unwrap();
    assert_eq!(observations[0].0, "resource.start.duration_ms");
    assert!(observations[0].1 >= 0.0);
}

#[test]
fn start_records_failure_observability() {
    let logger = RecordingLogger::default();
    let metrics = RecordingMetrics::default();
    let state = ResourceManagerState::default();

    let starter = make_starter(logger.clone(), metrics.clone());
    let result = starter.start(&state, &make_job("job-404"), 1);

    assert!(result.is_err());

    let error_entries = logger.error_entries.lock().unwrap();
    assert_eq!(error_entries.len(), 1);
    assert_eq!(error_entries[0].0, "Failed to start resources");
    assert_eq!(error_entries[0].1.get("job_id").unwrap(), "job-404");

    let increments = metrics.increments.lock().unwrap();
    assert!(increments.contains(&("resource.start.failure".to_string(), 1.0)));
    assert!(!increments.iter().any(|(n, _)| n == "resource.start.success"));
}
