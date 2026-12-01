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
};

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
        resources: Resource { cpu: 1.0, memory: 1024.0 },
        network: vec![],
    }
}

fn configured_state(job_id: &str) -> ResourceManagerState {
    let mut state = ResourceManagerState::default();
    let configurer = ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
    };
    configurer.configure(&mut state, &make_job(job_id)).unwrap();
    state
}

#[test]
fn cleanup_removes_allocation_from_state() {
    let mut state = configured_state("job-123");
    let result = CleanupResources.cleanup(&mut state, "job-123".to_string());
    assert!(result.is_ok());
    assert!(state.allocations.get("job-123").is_none());
    assert!(state.allocations.is_empty());
}

#[test]
fn cleanup_is_idempotent_when_no_allocation_exists() {
    let mut state = ResourceManagerState::default();
    let result = CleanupResources.cleanup(&mut state, "job-999".to_string());
    assert!(result.is_ok());
}

#[test]
fn cleanup_does_not_remove_other_jobs() {
    let mut state = configured_state("job-1");
    let configurer = ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
    };
    configurer.configure(&mut state, &make_job("job-2")).unwrap();

    CleanupResources.cleanup(&mut state, "job-1".to_string()).unwrap();

    assert!(state.allocations.get("job-1").is_none());
    assert!(state.allocations.get("job-2").is_some());
    assert_eq!(state.allocations.len(), 1);
}
