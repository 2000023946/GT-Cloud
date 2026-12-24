#[cfg(test)]
mod tests {
    use crate::{
        domain::{
            app::App,
            job::{Job, JobStatus},
            resource::Resource,
        }, infrastructure::{file_system::real_file_system::RealFileSystem, process_spawner::linux_process_spawner::LinuxProcessSpawner, runtime::runtime_facade::runtime_facade::RuntimeFacade, stop_runtime_adapter::linux_stop_runtime_adapter::LinuxStopRuntimeOsAdapter, working_directory_manager::working_directory_manager::WorkingDirectoryManager}, ports::runtime::Runtime,
    };

    fn create_test_job() -> Job {
        Job {
            id: "failure-test-001".to_string(),
            name: "External Process Termination Test".to_string(),
            app: App {
                id: "failure-test-app".to_string(),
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
    fn test_runtime_handles_external_process_termination() {
        let facade = RuntimeFacade::new(

            WorkingDirectoryManager::new(RealFileSystem),
            LinuxProcessSpawner::new(),
            LinuxStopRuntimeOsAdapter::new(),
        );
        let job = create_test_job();

        // 1. Configure the job.
        facade
            .configure(&job)
            .expect("Job configuration failed");

        // 2. Start the job.
        facade
            .start(&job)
            .expect("Job start failed");

        // 3. Retrieve the process PID.
        let process = facade
            .runtime_state()
            .get_process(&job.id)
            .expect("Process state not found");

        let pid = process.pid.expect("Process PID not found");

        println!("Running process PID: {}", pid);

        // 4. Kill the process externally using SIGKILL.
        let kill_result = unsafe {
            libc::kill(pid as libc::pid_t, libc::SIGKILL)
        };

        assert_eq!(
            kill_result,
            0,
            "Failed to externally terminate process"
        );

        println!("SIGKILL sent to process");

        // 5. Verify that the process can no longer be signaled.
        let stop_result = facade.stop(job.id.clone());

        assert!(
            stop_result.is_ok(),
            "Stopping an externally terminated process should succeed"
        );

        // 6. Clean up the terminated job.
        facade
            .cleanup(job.id.clone())
            .expect("Job cleanup failed");

        // 7. Verify that process and stack state were removed.
        assert!(
            !facade.runtime_state().contains_process(&job.id),
            "Process state should have been removed"
        );

        assert!(
            !facade.runtime_state().contains_stack(&job.id),
            "Child stack should have been removed"
        );

        println!("Process and stack state successfully removed");
    }
}