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
fn start_succeeds_when_configured() {
    let state = configured_state("job-123");
    let result = StartResources.start(&state, &make_job("job-123"), 42);
    assert!(result.is_ok());
}

#[test]
fn start_fails_when_configure_not_called() {
    let state = ResourceManagerState::default();
    let result = StartResources.start(&state, &make_job("job-999"), 1);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("job-999"));
}
