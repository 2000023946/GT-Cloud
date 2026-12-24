#[cfg(test)]
mod tests {
    use std::sync::{Arc, Barrier};
    use std::thread;

    use crate::infrastructure::file_system::real_file_system::RealFileSystem;
use crate::infrastructure::process_spawner::linux_process_spawner::LinuxProcessSpawner;
use crate::infrastructure::runtime::runtime_facade::runtime_facade::RuntimeFacade;
use crate::infrastructure::stop_runtime_adapter::linux_stop_runtime_adapter::LinuxStopRuntimeOsAdapter;
use crate::infrastructure::working_directory_manager::working_directory_manager::WorkingDirectoryManager;
use crate::ports::runtime::Runtime;
use crate::{
        domain::{
            app::App,
            job::{Job, JobStatus},
            resource::Resource,
        },
    };

    fn create_test_job(id: usize) -> Job {
        let job_id = format!("concurrent-job-{id}");

        Job {
            id: job_id.clone(),
            name: format!("Concurrent Test Job {id}"),
            app: App {
                id: format!("test-app-{id}"),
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
    fn test_multiple_jobs_run_concurrently() {
        const JOB_COUNT: usize = 4;

        let facade = Arc::new(RuntimeFacade::new(
            WorkingDirectoryManager::new(RealFileSystem),
            LinuxProcessSpawner::new(),
            LinuxStopRuntimeOsAdapter::new(),
        ));
        let start_barrier = Arc::new(Barrier::new(JOB_COUNT));

        let jobs: Vec<Job> = (0..JOB_COUNT)
            .map(create_test_job)
            .collect();

        // Configure each job on a separate thread, then synchronize starts.
        let start_handles: Vec<_> = jobs
            .iter()
            .cloned()
            .map(|job| {
                let facade = Arc::clone(&facade);
                let barrier = Arc::clone(&start_barrier);

                thread::spawn(move || {
                    facade
                        .configure(&job)
                        .expect("Concurrent job configuration failed");

                    barrier.wait();

                    facade
                        .start(&job)
                        .expect("Concurrent job start failed");

                    job
                })
            })
            .collect();

        let started_jobs: Vec<Job> = start_handles
            .into_iter()
            .map(|handle| {
                handle.join().expect("Job start thread panicked")
            })
            .collect();

        // Stop all jobs concurrently.
        let stop_barrier = Arc::new(Barrier::new(JOB_COUNT));

        let stop_handles: Vec<_> = started_jobs
            .iter()
            .cloned()
            .map(|job| {
                let facade = Arc::clone(&facade);
                let barrier = Arc::clone(&stop_barrier);

                thread::spawn(move || {
                    barrier.wait();

                    facade
                        .stop(job.id.clone())
                        .expect("Concurrent job stop failed");

                    job
                })
            })
            .collect();

        let stopped_jobs: Vec<Job> = stop_handles
            .into_iter()
            .map(|handle| {
                handle.join().expect("Job stop thread panicked")
            })
            .collect();

        // Clean up each job concurrently after all stop operations finish.
        let cleanup_handles: Vec<_> = stopped_jobs
            .into_iter()
            .map(|job| {
                let facade = Arc::clone(&facade);

                thread::spawn(move || {
                    facade
                        .cleanup(job.id.clone())
                        .expect("Concurrent job cleanup failed");

                    job.id
                })
            })
            .collect();

        for handle in cleanup_handles {
            let job_id = handle
                .join()
                .expect("Job cleanup thread panicked");

            assert!(
                !facade.runtime_state().contains_process(&job_id),
                "Process state for {} was not removed",
                job_id
            );

            assert!(
                !facade.runtime_state().contains_stack(&job_id),
                "Stack state for {} was not removed",
                job_id
            );
        }
    }
}