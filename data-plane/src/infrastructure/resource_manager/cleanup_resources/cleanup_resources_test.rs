use std::sync::{Arc, Mutex};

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
        start_resources::cgroup_os_adapter::CgroupOsAdapter,
        states::resource_manager_state::ResourceManagerState,
    },
};

#[derive(Clone, Default)]
struct MockCgroupOsAdapter {
    removed_dirs: Arc<Mutex<Vec<String>>>,
    fail_remove: Arc<Mutex<bool>>,
}

impl CgroupOsAdapter for MockCgroupOsAdapter {
    fn create_dir(&self, _path: &str) -> Result<(), String> {
        Ok(())
    }

    fn write_file(&self, _path: &str, _content: &str) -> Result<(), String> {
        Ok(())
    }

    fn remove_dir(&self, path: &str) -> Result<(), String> {
        if *self.fail_remove.lock().unwrap() {
            return Err(format!("simulated failure removing {}", path));
        }
        self.removed_dirs.lock().unwrap().push(path.to_string());
        Ok(())
    }
}

fn configured_state(job_id: &str) -> ResourceManagerState {
    let mut state = ResourceManagerState::default();
    let configurer = ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
    };
    let job = Job {
        id: job_id.to_string(),
        app: App {
            id: "app-123".to_string(),
            code_path: "/code".to_string(),
            command: "python app.py".to_string(),
            environment: vec![],
        },
        name: "test-job".to_string(),
        status: JobStatus::Received,
        resources: Resource { cpu: 1.0, memory: 512.0 },
    };
    configurer.configure(&mut state, &job).unwrap();
    state
}

#[test]
fn cleanup_removes_cgroup_directory() {
    let adapter = MockCgroupOsAdapter::default();
    let mut state = configured_state("job-123");
    let cleaner = CleanupResources { os_adapter: adapter.clone() };

    cleaner.cleanup(&mut state, "job-123".to_string()).unwrap();

    let dirs = adapter.removed_dirs.lock().unwrap();
    assert!(dirs.contains(&"/sys/fs/cgroup/gt-cloud/job-123".to_string()));
}

#[test]
fn cleanup_removes_allocation_from_state() {
    let adapter = MockCgroupOsAdapter::default();
    let mut state = configured_state("job-123");
    let cleaner = CleanupResources { os_adapter: adapter };

    cleaner.cleanup(&mut state, "job-123".to_string()).unwrap();

    assert!(state.allocations.get("job-123").is_none());
}

#[test]
fn cleanup_succeeds_for_unknown_job() {
    let adapter = MockCgroupOsAdapter::default();
    let mut state = ResourceManagerState::default();
    let cleaner = CleanupResources { os_adapter: adapter };

    let result = cleaner.cleanup(&mut state, "job-does-not-exist".to_string());

    assert!(result.is_ok());
}

#[test]
fn cleanup_fails_when_cgroup_removal_fails() {
    let adapter = MockCgroupOsAdapter {
        fail_remove: Arc::new(Mutex::new(true)),
        ..Default::default()
    };
    let mut state = configured_state("job-123");
    let cleaner = CleanupResources { os_adapter: adapter };

    let result = cleaner.cleanup(&mut state, "job-123".to_string());

    assert!(result.is_err());
    // Allocation not removed when cgroup removal failed
    assert!(state.allocations.get("job-123").is_some());
}
