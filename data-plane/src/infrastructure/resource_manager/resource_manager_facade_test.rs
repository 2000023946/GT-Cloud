use std::{sync::Arc, thread};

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
    ports::resource_manager::ResourceManager,
};

fn make_job(id: &str, cpu: f32, memory: f32) -> Job {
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

#[test]
fn lifecycle_configure_start_cleanup() {
    let mut state = ResourceManagerState::default();
    let configurer = ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
    };
    let starter = StartResources;

    let job = make_job("job-123", 2.0, 4096.0);

    configurer.configure(&mut state, &job).unwrap();
    assert!(state.allocations.contains_key("job-123"));

    starter.start(&state, &job, 1234).unwrap();

    state.allocations.remove("job-123");
    assert!(state.allocations.get("job-123").is_none());
}

#[test]
fn start_before_configure_returns_error() {
    let state = ResourceManagerState::default();
    let result = StartResources.start(&state, &make_job("job-never-configured", 1.0, 1024.0), 1);
    assert!(result.is_err());
}

#[test]
fn concurrent_configure_all_jobs_stored() {
    use std::sync::Mutex;

    let state = Arc::new(Mutex::new(ResourceManagerState::default()));
    let configurer = Arc::new(ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
    });

    let handles: Vec<_> = (0..50)
        .map(|i| {
            let state = Arc::clone(&state);
            let configurer = Arc::clone(&configurer);
            thread::spawn(move || {
                let mut state = state.lock().unwrap();
                configurer
                    .configure(&mut state, &make_job(&format!("job-{i}"), 1.0, 1024.0))
                    .unwrap();
            })
        })
        .collect();

    for h in handles {
        h.join().unwrap();
    }

    assert_eq!(state.lock().unwrap().allocations.len(), 50);
}
