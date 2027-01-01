
#[cfg(test)]
mod tests {
    use crate::{
        domain::{
            app::App,
            job::{Job, JobStatus},
            resource::Resource,
        }, infrastructure::{
            file_system::real_file_system::RealFileSystem, process_spawner::linux_process_spawner::LinuxProcessSpawner, runtime::runtime_facade::runtime_facade::RuntimeFacade, stop_runtime_adapter::linux_stop_runtime_adapter::LinuxStopRuntimeOsAdapter, working_directory_manager::working_directory_manager::WorkingDirectoryManager,
        }, ports::runtime::Runtime,
    };

    fn create_test_job() -> Job {
        Job {
            id: "integration-test-001".to_string(),
            name: "Integration Test".to_string(),
            app: App {
                id: "test-app".to_string(),
                code_path: String::new(),
                command: "sleep 30".to_string(),
                environment: vec![],
            },
            status: JobStatus::Received,
            resources: Resource {
                cpu: 1.0,
                memory: (128 * 1024 * 1024) as f32,
            },
        }
    }

    #[test]
    fn test_complete_runtime_lifecycle() {
        let facade = RuntimeFacade::new(

            WorkingDirectoryManager::new(RealFileSystem),
            LinuxProcessSpawner::new(),
            LinuxStopRuntimeOsAdapter::new(),
        );

        let job = create_test_job();

        // 1. Configure
        facade
            .configure(&job)
            .expect("Configuration failed");

        println!("Job configured");

        // 2. Start
        facade
            .start(&job)
            .expect("Starting job failed");

        println!("Job started");

        // 3. Stop
        facade
            .stop(job.id.clone())
            .expect("Stopping job failed");

        println!("Job stopped");

        // 4. Cleanup
        facade
            .cleanup(job.id.clone())
            .expect("Cleanup failed");

        println!("Job cleaned up");
    }

    // #[test]
    // fn test_delete_all_jobs_succeeds() {
    //     let facade = RuntimeFacade::new(
    //         WorkingDirectoryManager::new(RealFileSystem),
    //         LinuxProcessSpawner::new(),
    //         LinuxStopRuntimeOsAdapter::new(),
    //     );

    //     let result = facade.delete_all_jobs();

    //     assert!(result.is_ok());
    //     assert!(facade.get_jobs().unwrap().is_empty());
    // }

    // #[test]
    // fn test_delete_all_jobs_removes_all_processes() {
    //     let facade = RuntimeFacade::new(
    //         WorkingDirectoryManager::new(RealFileSystem),
    //         LinuxProcessSpawner::new(),
    //         LinuxStopRuntimeOsAdapter::new(),
    //     );

    //     let job = create_test_job();

    //     facade.configure(&job).expect("Configuration failed");
    //     facade.start(&job).expect("Starting job failed");

    //     assert_eq!(facade.get_jobs().unwrap().len(), 1);

    //     let result = facade.delete_all_jobs();

    //     assert!(result.is_ok());
    //     assert!(facade.get_jobs().unwrap().is_empty());
    // }
}
