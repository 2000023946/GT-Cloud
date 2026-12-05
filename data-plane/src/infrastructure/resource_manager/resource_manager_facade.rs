use std::sync::Mutex;

use crate::{
    domain::job::Job,
    infrastructure::resource_manager::{
        cleanup_resources::cleanup_resources::CleanupResources,
        configure_resources::configure_resources::ConfigureResources,
        helpers::resource_path_manager::ResourcePathManager,
        start_resources::{
            cgroup_os_adapter::{CgroupOsAdapter, LinuxCgroupOsAdapter},
            start_resources::StartResources,
        },
        states::resource_manager_state::ResourceManagerState,
        stop_resources::stop_resources::StopResources,
    },
    ports::resource_manager::ResourceManager,
};

pub struct ResourceManagerFacade<O: CgroupOsAdapter> {
    state: Mutex<ResourceManagerState>,
    configure: ConfigureResources,
    start: StartResources<O>,
    stop: StopResources<O>,
    cleanup: CleanupResources<O>,
}

impl ResourceManagerFacade<LinuxCgroupOsAdapter> {
    pub fn new(resource_root: String) -> Self {
        Self::with_adapter(resource_root, LinuxCgroupOsAdapter)
    }
}

impl<O: CgroupOsAdapter + Clone> ResourceManagerFacade<O> {
    pub fn with_adapter(resource_root: String, adapter: O) -> Self {
        let base = "/sys/fs/cgroup";
        let init = format!("{}/init", base);

        adapter.create_dir(&init).unwrap_or_else(|e| panic!("{}", e));

        // Move everything, retrying because PIDs can appear or exit between reads
        for _ in 0..5 {
            let procs = std::fs::read_to_string(format!("{}/cgroup.procs", base)).unwrap_or_default();
            if procs.trim().is_empty() { break; }
            for pid in procs.lines() {
                let _ = adapter.write_file(&format!("{}/cgroup.procs", init), pid);
            }
        }

        // Verify the parent is empty before continuing
        let left = std::fs::read_to_string(format!("{}/cgroup.procs", base)).unwrap_or_default();
        // println!("procs left in parent: {:?}", left);

        adapter
            .write_file(&format!("{}/cgroup.subtree_control", base), "+cpu +memory")
            .unwrap_or_else(|e| panic!("enable on parent failed: {}", e));
        
        // create directory 
        adapter
            .create_dir("/sys/fs/cgroup/gt-cloud")
            .unwrap_or_else(|e| panic!("failed to create gt-cloud directory: {}", e));
        adapter
            .write_file(&format!("{}/gt-cloud/cgroup.subtree_control", base), "+cpu +memory")
            .unwrap_or_else(|e| panic!("enable on parent failed: {}", e));
        // verify it can create and c group children
        Self {
            state: Mutex::new(ResourceManagerState::default()),
            configure: ConfigureResources {
                resource_path_manager: ResourcePathManager { root: resource_root },
            },
            start: StartResources { os_adapter: adapter.clone() },
            stop: StopResources { os_adapter: adapter.clone() },
            cleanup: CleanupResources { os_adapter: adapter },
        }
    }
}

impl<O: CgroupOsAdapter> ResourceManager for ResourceManagerFacade<O> {
    fn configure(&self, job: &Job) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|e| format!("state lock poisoned: {}", e))?;
        self.configure.configure(&mut state, job)
    }

    fn start(&self, job: &Job, pid: u32) -> Result<(), String> {
        let state = self.state.lock().map_err(|e| format!("state lock poisoned: {}", e))?;
        self.start.start(&state, job, pid)
    }

    fn stop(&self, job_id: String) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|e| format!("state lock poisoned: {}", e))?;
        self.stop.stop(&mut state, job_id)
    }

    fn cleanup(&self, job_id: String) -> Result<(), String> {
        let mut state = self.state.lock().map_err(|e| format!("state lock poisoned: {}", e))?;
        self.cleanup.cleanup(&mut state, job_id)
    }
}

#[cfg(test)]
mod resource_manager_facade_test {
    use std::sync::{Arc, Mutex};

    use crate::{
        domain::{
            app::App,
            job::{Job, JobStatus},
            resource::Resource,
        },
        infrastructure::resource_manager::{
            resource_manager_facade::ResourceManagerFacade,
            start_resources::cgroup_os_adapter::CgroupOsAdapter,
        },
        ports::resource_manager::ResourceManager,
    };

    #[derive(Clone, Default)]
    struct MockAdapter {
        created_dirs: Arc<Mutex<Vec<String>>>,
        written_files: Arc<Mutex<Vec<(String, String)>>>,
        removed_dirs: Arc<Mutex<Vec<String>>>,
    }

    impl CgroupOsAdapter for MockAdapter {
        fn create_dir(&self, path: &str) -> Result<(), String> {
            self.created_dirs.lock().unwrap().push(path.to_string());
            Ok(())
        }
        fn write_file(&self, path: &str, content: &str) -> Result<(), String> {
            self.written_files.lock().unwrap().push((path.to_string(), content.to_string()));
            Ok(())
        }
        fn remove_dir(&self, path: &str) -> Result<(), String> {
            self.removed_dirs.lock().unwrap().push(path.to_string());
            Ok(())
        }
    }

    fn make_job(id: &str) -> Job {
        Job {
            id: id.to_string(),
            app: App {
                id: "app-1".to_string(),
                code_path: "/code".to_string(),
                command: "python main.py".to_string(),
                environment: vec![],
            },
            name: "test-job".to_string(),
            status: JobStatus::Received,
            resources: Resource { cpu: 1.0, memory: 512.0 },
        }
    }

    fn make_facade() -> (ResourceManagerFacade<MockAdapter>, MockAdapter) {
        let adapter = MockAdapter::default();
        let facade = ResourceManagerFacade::with_adapter(
            "/var/lib/gt-cloud/resources".to_string(),
            adapter.clone(),
        );
        (facade, adapter)
    }

    #[test]
    fn full_lifecycle_configure_start_stop_cleanup() {
        let (facade, adapter) = make_facade();
        let job = make_job("job-123");

        facade.configure(&job).unwrap();
        facade.start(&job, 9999).unwrap();
        facade.stop("job-123".to_string()).unwrap();
        facade.cleanup("job-123".to_string()).unwrap();

        assert!(adapter.created_dirs.lock().unwrap().contains(&"/sys/fs/cgroup/gt-cloud/job-123".to_string()));
        assert!(adapter.written_files.lock().unwrap().iter().any(|(p, _)| p.ends_with("cgroup.procs")));
        assert_eq!(adapter.removed_dirs.lock().unwrap().len(), 2);
    }

    #[test]
    fn start_fails_when_configure_not_called() {
        let (facade, _) = make_facade();
        let job = make_job("job-456");

        let result = facade.start(&job, 1);

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("job-456"));
    }

    #[test]
    fn stop_succeeds_for_unconfigured_job() {
        let (facade, _) = make_facade();

        let result = facade.stop("job-unknown".to_string());

        assert!(result.is_ok());
    }

    #[test]
    fn cleanup_succeeds_for_unconfigured_job() {
        let (facade, _) = make_facade();

        let result = facade.cleanup("job-unknown".to_string());

        assert!(result.is_ok());
    }

    #[test]
    fn multiple_jobs_are_isolated() {
        let (facade, adapter) = make_facade();

        facade.configure(&make_job("job-a")).unwrap();
        facade.configure(&make_job("job-b")).unwrap();
        facade.start(&make_job("job-a"), 1).unwrap();
        facade.start(&make_job("job-b"), 2).unwrap();

        let dirs = adapter.created_dirs.lock().unwrap();
        assert!(dirs.contains(&"/sys/fs/cgroup/gt-cloud/job-a".to_string()));
        assert!(dirs.contains(&"/sys/fs/cgroup/gt-cloud/job-b".to_string()));
    }
}
