use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    thread,
};

use crate::{
    domain::{
        app::App,
        job::{Job, JobStatus},
        resource::Resource,
    },
    infrastructure::resource_manager::{
        monitor_resources::monitor_resources_os_adapter::ResourceMonitorOsAdapter,
        resource_manager_facade::ResourceManagerFacade,
        states::resource_manager_state::ResourceManagerState,
    },
    ports::{logger::Logger, metrics::Metrics, resource_manager::ResourceManager},
};

#[derive(Clone, Default)]
struct NoopLogger;

impl Logger for NoopLogger {
    fn info(&self, _: &str, _: HashMap<String, String>) {}
    fn error(&self, _: &str, _: HashMap<String, String>) {}
}

#[derive(Clone, Default)]
struct NoopMetrics;

impl Metrics for NoopMetrics {
    fn increment(&self, _: &str, _: f64) {}
    fn observe(&self, _: &str, _: f64) {}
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

// A stub OS adapter injectable into MonitorResources for lifecycle tests.
// (ResourceManagerFacade uses LinuxResourceMonitorOsAdapter in production;
// we test the lifecycle via ResourceManagerState directly here.)

#[test]
fn lifecycle_configure_start_cleanup() {
    use crate::infrastructure::resource_manager::{
        cleanup_resources::cleanup_resources::CleanupResources,
        configure_resources::configure_resources::ConfigureResources,
        helpers::resource_path_manager::ResourcePathManager,
        start_resources::start_resources::StartResources,
    };

    let state = ResourceManagerState::default();

    let configurer: ConfigureResources<NoopLogger, NoopMetrics> = ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
        logger: Default::default(),
        metrics: Default::default(),
    };
    let starter: StartResources<NoopLogger, NoopMetrics> =
        StartResources { logger: Default::default(), metrics: Default::default() };
    let cleaner: CleanupResources<NoopLogger, NoopMetrics> =
        CleanupResources { logger: Default::default(), metrics: Default::default() };

    let job = make_job("job-123", 2, 4096);

    configurer.configure(&state, job.clone()).unwrap();
    assert_eq!(state.get_allocation("job-123").unwrap().pid, None);

    starter.start(&state, &job, 1234).unwrap();
    assert_eq!(state.get_allocation("job-123").unwrap().pid, Some(1234));

    cleaner.cleanup(&state, &job).unwrap();
    assert!(state.get_allocation("job-123").is_none());
}

#[test]
fn concurrent_configure_all_jobs_stored() {
    use crate::infrastructure::resource_manager::{
        configure_resources::configure_resources::ConfigureResources,
        helpers::resource_path_manager::ResourcePathManager,
    };
    use std::sync::Arc;

    let state = Arc::new(ResourceManagerState::default());
    let configurer: Arc<ConfigureResources<NoopLogger, NoopMetrics>> = Arc::new(ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
        logger: Default::default(),
        metrics: Default::default(),
    });

    let handles: Vec<_> = (0..50)
        .map(|i| {
            let state = Arc::clone(&state);
            let configurer = Arc::clone(&configurer);
            thread::spawn(move || {
                configurer
                    .configure(&state, make_job(&format!("job-{i}"), 1, 1024))
                    .unwrap();
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }

    assert_eq!(state.len(), 50);
}

#[test]
fn start_before_configure_returns_error() {
    use crate::infrastructure::resource_manager::start_resources::start_resources::StartResources;

    let state = ResourceManagerState::default();
    let starter: StartResources<NoopLogger, NoopMetrics> =
        StartResources { logger: Default::default(), metrics: Default::default() };

    let result = starter.start(&state, &make_job("job-never-configured", 1, 1024), 1);

    assert!(result.is_err());
}
