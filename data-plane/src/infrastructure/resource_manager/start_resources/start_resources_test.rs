use std::sync::{Arc, Mutex};

use crate::{
    domain::{
        app::App,
        job::{Job, JobStatus},
        resource::Resource,
    },
    infrastructure::resource_manager::{
        configure_resources::configure_resources::ConfigureResources,
        helpers::resource_path_manager::ResourcePathManager,
        start_resources::{
            cgroup_os_adapter::CgroupOsAdapter,
            start_resources::StartResources,
        },
        states::resource_manager_state::ResourceManagerState,
    },
};

#[derive(Clone, Default)]
struct MockCgroupOsAdapter {
    created_dirs: Arc<Mutex<Vec<String>>>,
    written_files: Arc<Mutex<Vec<(String, String)>>>,
    fail_on: Arc<Mutex<Option<String>>>,
}

impl CgroupOsAdapter for MockCgroupOsAdapter {
    fn create_dir(&self, path: &str) -> Result<(), String> {
        if let Some(fail) = self.fail_on.lock().unwrap().as_ref() {
            if path.contains(fail.as_str()) {
                return Err(format!("simulated failure creating {}", path));
            }
        }
        self.created_dirs.lock().unwrap().push(path.to_string());
        Ok(())
    }

    fn write_file(&self, path: &str, content: &str) -> Result<(), String> {
        if let Some(fail) = self.fail_on.lock().unwrap().as_ref() {
            if path.contains(fail.as_str()) {
                return Err(format!("simulated failure writing {}", path));
            }
        }
        self.written_files.lock().unwrap().push((path.to_string(), content.to_string()));
        Ok(())
    }

    fn remove_dir(&self, _path: &str) -> Result<(), String> {
        Ok(())
    }
}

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
    }
}

fn configured_state(job_id: &str, cpu: f32, memory: f32) -> ResourceManagerState {
    let mut state = ResourceManagerState::default();
    let configurer = ConfigureResources {
        resource_path_manager: ResourcePathManager {
            root: "/var/lib/gt-cloud/resources".to_string(),
        },
    };
    configurer.configure(&mut state, &make_job(job_id, cpu, memory)).unwrap();
    state
}

#[test]
fn start_creates_cgroup_directory() {
    let adapter = MockCgroupOsAdapter::default();
    let state = configured_state("job-123", 2.0, 512.0);
    let starter = StartResources { os_adapter: adapter.clone() };

    starter.start(&state, &make_job("job-123", 2.0, 512.0), 1234).unwrap();

    let dirs = adapter.created_dirs.lock().unwrap();
    assert!(dirs.contains(&"/sys/fs/cgroup/gt-cloud/job-123".to_string()));
}

#[test]
fn start_writes_correct_memory_limit() {
    let adapter = MockCgroupOsAdapter::default();
    let state = configured_state("job-123", 2.0, 512.0);
    let starter = StartResources { os_adapter: adapter.clone() };

    starter.start(&state, &make_job("job-123", 2.0, 512.0), 1234).unwrap();

    let files = adapter.written_files.lock().unwrap();
    // 512 MB * 1024 * 1024 = 536870912 bytes
    assert!(files.iter().any(|(path, content)|
        path == "/sys/fs/cgroup/gt-cloud/job-123/memory.max" &&
        content == "536870912"
    ));
}

#[test]
fn start_writes_correct_cpu_limit() {
    let adapter = MockCgroupOsAdapter::default();
    let state = configured_state("job-123", 2.0, 512.0);
    let starter = StartResources { os_adapter: adapter.clone() };

    starter.start(&state, &make_job("job-123", 2.0, 512.0), 1234).unwrap();

    let files = adapter.written_files.lock().unwrap();
    // 2 cores × 100000 period = 200000 quota
    assert!(files.iter().any(|(path, content)|
        path == "/sys/fs/cgroup/gt-cloud/job-123/cpu.max" &&
        content == "200000 100000"
    ));
}

#[test]
fn start_writes_pid_to_cgroup_procs() {
    let adapter = MockCgroupOsAdapter::default();
    let state = configured_state("job-123", 2.0, 512.0);
    let starter = StartResources { os_adapter: adapter.clone() };

    starter.start(&state, &make_job("job-123", 2.0, 512.0), 1234).unwrap();

    let files = adapter.written_files.lock().unwrap();
    assert!(files.iter().any(|(path, content)|
        path == "/sys/fs/cgroup/gt-cloud/job-123/cgroup.procs" &&
        content == "1234"
    ));
}

#[test]
fn start_fails_when_configure_not_called() {
    let state = ResourceManagerState::default();
    let starter = StartResources { os_adapter: MockCgroupOsAdapter::default() };

    let result = starter.start(&state, &make_job("job-999", 1.0, 512.0), 1);

    assert!(result.is_err());
    assert!(result.unwrap_err().contains("job-999"));
}

#[test]
fn start_fails_when_cgroup_write_fails() {
    let adapter = MockCgroupOsAdapter {
        fail_on: Arc::new(Mutex::new(Some("memory.max".to_string()))),
        ..Default::default()
    };
    let state = configured_state("job-123", 2.0, 512.0);
    let starter = StartResources { os_adapter: adapter };

    let result = starter.start(&state, &make_job("job-123", 2.0, 512.0), 1234);

    assert!(result.is_err());
}

#[test]
fn start_cpu_conversion_one_core() {
    let adapter = MockCgroupOsAdapter::default();
    let state = configured_state("job-123", 1.0, 512.0);
    let starter = StartResources { os_adapter: adapter.clone() };

    starter.start(&state, &make_job("job-123", 1.0, 512.0), 1).unwrap();

    let files = adapter.written_files.lock().unwrap();
    assert!(files.iter().any(|(path, content)|
        path == "/sys/fs/cgroup/gt-cloud/job-123/cpu.max" &&
        content == "100000 100000"
    ));
}
