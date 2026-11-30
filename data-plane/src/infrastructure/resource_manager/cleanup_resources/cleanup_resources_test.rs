use std::{collections::HashMap, sync::{Arc, Mutex}};

use crate::{
    domain::{
        app::App,
        job::{Job, JobStatus},
        resource::Resource,
    },
    infrastructure::resource_manager::{
        cleanup_resources::cleanup_resources::CleanupResources,
        configure_resources::configure_resources::ConfigureResources,
        helpers::resource_path_manager::ResourcePathManager,
        states::resource_manager_state::ResourceManagerState,
    },
    ports::{logger::Logger, metrics::Metrics},
};

type LogEntry = (String, HashMap<String, String>);

#[derive(Clone, Default)]
struct RecordingLogger {
    info_entries: Arc<Mutex<Vec<LogEntry>>>,
}

impl Logger for RecordingLogger {
    fn info(&self, message: &str, fields: HashMap<String, String>) {
        self.info_entries.lock().unwrap().push((message.to_string(), fields));
    }
    fn error(&self, _message: &str, _fields: HashMap<String, String>) {}
}

#[derive(Clone, Default)]
struct RecordingMetrics {
    increments: Arc<Mutex<Vec<(String, f64)>>>,
    observations: Arc<Mutex<Vec<(String, f64)>>>,
}

impl Metrics for RecordingMetrics {
    fn increment(&self, name: &str, value: f64) {
        self.increments.lock().unwrap().push((name.to_string(), value));
    }
    fn observe(&self, name: &str, value: f64) {
        self.observations.lock().unwrap().push((name.to_string(), value));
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

fn configured_state(job_id: &str) -> ResourceManagerState {
    let state = ResourceManagerState::default();
    let configurer: ConfigureResources<RecordingLogger, RecordingMetrics> = ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
        logger: Default::default(),
        metrics: Default::default(),
    };
    configurer.configure(&state, make_job(job_id)).unwrap();
    state
}

fn make_cleaner(
    logger: RecordingLogger,
    metrics: RecordingMetrics,
) -> CleanupResources<RecordingLogger, RecordingMetrics> {
    CleanupResources { logger, metrics }
}

#[test]
fn cleanup_removes_allocation_from_state() {
    let state = configured_state("job-123");
    let cleaner = make_cleaner(Default::default(), Default::default());

    let result = cleaner.cleanup(&state, &make_job("job-123"));

    assert!(result.is_ok());
    assert!(state.get_allocation("job-123").is_none());
    assert!(state.is_empty());
}

#[test]
fn cleanup_is_idempotent_when_no_allocation_exists() {
    let state = ResourceManagerState::default();
    let cleaner = make_cleaner(Default::default(), Default::default());

    let result = cleaner.cleanup(&state, &make_job("job-999"));

    assert!(result.is_ok());
}

#[test]
fn cleanup_does_not_remove_other_jobs() {
    let state = configured_state("job-1");
    let configurer: ConfigureResources<RecordingLogger, RecordingMetrics> = ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
        logger: Default::default(),
        metrics: Default::default(),
    };
    configurer.configure(&state, make_job("job-2")).unwrap();

    let cleaner = make_cleaner(Default::default(), Default::default());
    cleaner.cleanup(&state, &make_job("job-1")).unwrap();

    assert!(state.get_allocation("job-1").is_none());
    assert!(state.get_allocation("job-2").is_some());
    assert_eq!(state.len(), 1);
}

#[test]
fn cleanup_records_observability() {
    let logger = RecordingLogger::default();
    let metrics = RecordingMetrics::default();
    let state = configured_state("job-123");

    let cleaner = make_cleaner(logger.clone(), metrics.clone());
    cleaner.cleanup(&state, &make_job("job-123")).unwrap();

    let info_entries = logger.info_entries.lock().unwrap();
    assert_eq!(info_entries[0].0, "Resources cleaned up for job");
    assert_eq!(info_entries[0].1.get("job_id").unwrap(), "job-123");

    let increments = metrics.increments.lock().unwrap();
    assert!(increments.contains(&("resource.cleanup.success".to_string(), 1.0)));

    let observations = metrics.observations.lock().unwrap();
    assert_eq!(observations[0].0, "resource.cleanup.duration_ms");
    assert!(observations[0].1 >= 0.0);
}
