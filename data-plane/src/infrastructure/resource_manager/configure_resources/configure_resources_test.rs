
use crate::{
    domain::{
        app::App,
        job::{Job, JobStatus},
        resource::Resource,
    },
    infrastructure::resource_manager::{
        configure_resources::configure_resources::ConfigureResources,
        helpers::resource_path_manager::ResourcePathManager,
        states::resource_manager_state::ResourceManagerState,
    },
};

fn make_configurer() -> ConfigureResources {
    ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
    }
}

fn make_job(id: &str, cpu: u32, memory: u64) -> Job {
    Job {
        id: id.to_string(),
        app: App {
            id: "app-123".to_string(),
            code_path: "/code".to_string(),
            command: "python app.py".to_string(),
            environment: vec![
                ("PORT".to_string(), "8080".to_string()),
                ("MODE".to_string(), "test".to_string()),
            ],
        },
        name: "test-job".to_string(),
        status: JobStatus::Received,
        resources: Resource {
            cpu: cpu as f32,
            memory: memory as f32,
        },
    }
}

#[test]
fn configure_stores_valid_allocation() {
    let configurer = make_configurer();
    let mut state = ResourceManagerState::default();

    let result = configurer.configure(&mut state, make_job("job-123", 2, 4096));

    assert!(result.is_ok());
    assert_eq!(state.allocations.get("job-123").unwrap().cpu, 2.0);
    assert_eq!(state.allocations.get("job-123").unwrap().memory, 4096.0);
    assert_eq!(
        state.allocations.get("job-123").unwrap().resource_path,
        "/var/lib/gt-cloud/resources/job-123"
    );
}

#[test]
fn configure_stores_multiple_jobs_separately() {
    let configurer = make_configurer();
    let mut state = ResourceManagerState::default();

    configurer
        .configure(&mut state, make_job("job-1", 1, 1024))
        .unwrap();
    configurer
        .configure(&mut state, make_job("job-2", 2, 2048))
        .unwrap();

    assert_eq!(state.allocations.len(), 2);
    assert_eq!(state.allocations.get("job-1").unwrap().cpu, 1.0);
    assert_eq!(state.allocations.get("job-2").unwrap().cpu, 2.0);
}

#[test]
fn configure_replaces_existing_valid_allocation() {
    let configurer = make_configurer();
    let mut state = ResourceManagerState::default();

    configurer
        .configure(&mut state, make_job("job-123", 1, 1024))
        .unwrap();
    configurer
        .configure(&mut state, make_job("job-123", 4, 8192))
        .unwrap();

    let allocation = state.allocations.get("job-123").unwrap();
    assert_eq!(state.allocations.len(), 1);
    assert_eq!(allocation.cpu, 4.0);
    assert_eq!(allocation.memory, 8192.0);
}

#[test]
fn configure_rejects_empty_job_id() {
    assert_configuration_fails(make_job("", 1, 1024), "Job ID cannot be empty");
}

#[test]
fn configure_rejects_whitespace_job_id() {
    assert_configuration_fails(make_job("   ", 1, 1024), "Job ID cannot be empty");
}

#[test]
fn configure_rejects_unsafe_job_id() {
    assert_configuration_fails(
        make_job("../job/123", 1, 1024),
        "Job ID may contain only letters, numbers, hyphens, and underscores",
    );
}

#[test]
fn configure_rejects_zero_cpu() {
    assert_configuration_fails(
        make_job("job-123", 0, 1024),
        "CPU allocation must be greater than zero",
    );
}

#[test]
fn configure_rejects_zero_memory() {
    assert_configuration_fails(
        make_job("job-123", 1, 0),
        "Memory allocation must be greater than zero",
    );
}

#[test]
fn failed_reconfiguration_preserves_previous_allocation() {
    let configurer = make_configurer();
    let mut state = ResourceManagerState::default();

    configurer
        .configure(&mut state, make_job("job-123", 1, 1024))
        .unwrap();

    let result = configurer.configure(&mut state, make_job("job-123", 0, 2048));

    assert!(result.is_err());

    let allocation = state.allocations.get("job-123").unwrap();
    assert_eq!(allocation.cpu, 1.0);
    assert_eq!(allocation.memory, 1024.0);
}

fn assert_configuration_fails(job: Job, expected_error: &str) {
    let configurer = make_configurer();
    let mut state = ResourceManagerState::default();

    let result = configurer.configure(&mut state, job);

    assert_eq!(result.unwrap_err(), expected_error);
    assert!(state.allocations.is_empty());
}
