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
        monitor_resources::{
            monitor_resources::MonitorResources,
            monitor_resources_os_adapter::ResourceMonitorOsAdapter,
        },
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
        self.info_entries.lock().unwrap().push((message.to_string(), fields));
    }
    fn error(&self, message: &str, fields: HashMap<String, String>) {
        self.error_entries.lock().unwrap().push((message.to_string(), fields));
    }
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

struct StubOsAdapter {
    memory_bytes: u64,
    cpu_usage: f32,
}

impl ResourceMonitorOsAdapter for StubOsAdapter {
    fn read_memory_bytes(&self, _pid: u32) -> Result<u64, String> {
        Ok(self.memory_bytes)
    }
    fn read_cpu_usage(&self, _pid: u32) -> Result<f32, String> {
        Ok(self.cpu_usage)
    }
}

struct FailingOsAdapter;

impl ResourceMonitorOsAdapter for FailingOsAdapter {
    fn read_memory_bytes(&self, _pid: u32) -> Result<u64, String> {
        Err("simulated read failure".to_string())
    }
    fn read_cpu_usage(&self, _pid: u32) -> Result<f32, String> {
        Err("simulated read failure".to_string())
    }
}

fn make_job(id: &str, cpu: u32, memory: u64) -> Job {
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
        resources: Resource { cpu, memory },
        network: vec![],
    }
}

fn configured_started_state(job_id: &str, cpu: u32, memory: u64, pid: u32) -> ResourceManagerState {
    let state = ResourceManagerState::default();
    let configurer: ConfigureResources<RecordingLogger, RecordingMetrics> = ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
        logger: Default::default(),
        metrics: Default::default(),
    };
    let starter: StartResources<RecordingLogger, RecordingMetrics> = StartResources {
        logger: Default::default(),
        metrics: Default::default(),
    };
    configurer.configure(&state, make_job(job_id, cpu, memory)).unwrap();
    starter.start(&state, &make_job(job_id, cpu, memory), pid).unwrap();
    state
}

#[test]
fn monitor_returns_usage_within_limits() {
    let state = configured_started_state("job-123", 2, 4096, 100);
    let monitor = MonitorResources {
        logger: RecordingLogger::default(),
        metrics: RecordingMetrics::default(),
        os_adapter: StubOsAdapter { memory_bytes: 2048, cpu_usage: 1.5 },
    };

    let result = monitor.monitor(&state, &make_job("job-123", 2, 4096)).unwrap();

    assert_eq!(result.memory_usage, 2048);
    assert_eq!(result.cpu_usage, 1.5);
    assert!(result.within_limits);
}

#[test]
fn monitor_detects_memory_over_limit() {
    let state = configured_started_state("job-123", 2, 1024, 100);
    let monitor = MonitorResources {
        logger: RecordingLogger::default(),
        metrics: RecordingMetrics::default(),
        os_adapter: StubOsAdapter { memory_bytes: 2048, cpu_usage: 0.5 },
    };

    let result = monitor.monitor(&state, &make_job("job-123", 2, 1024)).unwrap();

    assert!(!result.within_limits);
}

#[test]
fn monitor_detects_cpu_over_limit() {
    let state = configured_started_state("job-123", 1, 4096, 100);
    let monitor = MonitorResources {
        logger: RecordingLogger::default(),
        metrics: RecordingMetrics::default(),
        os_adapter: StubOsAdapter { memory_bytes: 1024, cpu_usage: 2.0 },
    };

    let result = monitor.monitor(&state, &make_job("job-123", 1, 4096)).unwrap();

    assert!(!result.within_limits);
}

#[test]
fn monitor_fails_when_no_allocation() {
    let state = ResourceManagerState::default();
    let monitor = MonitorResources {
        logger: RecordingLogger::default(),
        metrics: RecordingMetrics::default(),
        os_adapter: StubOsAdapter { memory_bytes: 0, cpu_usage: 0.0 },
    };

    let result = monitor.monitor(&state, &make_job("job-999", 1, 1024));

    assert!(result.is_err());
    assert!(result.unwrap_err().contains("job-999"));
}

#[test]
fn monitor_fails_when_no_pid() {
    let state = ResourceManagerState::default();
    let configurer: ConfigureResources<RecordingLogger, RecordingMetrics> = ConfigureResources {
        resource_path_manager: ResourcePathManager { root: "/var/lib/gt-cloud/resources".to_string() },
        logger: Default::default(),
        metrics: Default::default(),
    };
    configurer.configure(&state, make_job("job-123", 1, 1024)).unwrap();

    let monitor = MonitorResources {
        logger: RecordingLogger::default(),
        metrics: RecordingMetrics::default(),
        os_adapter: StubOsAdapter { memory_bytes: 0, cpu_usage: 0.0 },
    };

    let result = monitor.monitor(&state, &make_job("job-123", 1, 1024));

    assert!(result.is_err());
    assert!(result.unwrap_err().contains("start must be called before monitor"));
}

#[test]
fn monitor_fails_when_os_read_fails() {
    let state = configured_started_state("job-123", 1, 1024, 100);
    let monitor = MonitorResources {
        logger: RecordingLogger::default(),
        metrics: RecordingMetrics::default(),
        os_adapter: FailingOsAdapter,
    };

    let result = monitor.monitor(&state, &make_job("job-123", 1, 1024));

    assert!(result.is_err());
}

#[test]
fn monitor_records_success_observability() {
    let logger = RecordingLogger::default();
    let metrics = RecordingMetrics::default();
    let state = configured_started_state("job-123", 2, 4096, 55);

    let monitor = MonitorResources {
        logger: logger.clone(),
        metrics: metrics.clone(),
        os_adapter: StubOsAdapter { memory_bytes: 1024, cpu_usage: 0.5 },
    };
    monitor.monitor(&state, &make_job("job-123", 2, 4096)).unwrap();

    let info_entries = logger.info_entries.lock().unwrap();
    assert_eq!(info_entries[0].0, "Resources monitored for job");
    assert_eq!(info_entries[0].1.get("job_id").unwrap(), "job-123");

    let increments = metrics.increments.lock().unwrap();
    assert!(increments.contains(&("resource.monitor.success".to_string(), 1.0)));

    let observations = metrics.observations.lock().unwrap();
    assert_eq!(observations[0].0, "resource.monitor.duration_ms");
}

#[test]
fn monitor_records_failure_observability() {
    let logger = RecordingLogger::default();
    let metrics = RecordingMetrics::default();
    let state = ResourceManagerState::default();

    let monitor = MonitorResources {
        logger: logger.clone(),
        metrics: metrics.clone(),
        os_adapter: StubOsAdapter { memory_bytes: 0, cpu_usage: 0.0 },
    };
    let _ = monitor.monitor(&state, &make_job("job-404", 1, 1024));

    let error_entries = logger.error_entries.lock().unwrap();
    assert_eq!(error_entries[0].0, "Failed to monitor resources");

    let increments = metrics.increments.lock().unwrap();
    assert!(increments.contains(&("resource.monitor.failure".to_string(), 1.0)));
}
