
#[cfg(test)]
mod tests {
    use crate::{
        domain::{
            app::App,
            job::{Job, JobStatus},
            resource::Resource,
        },
        infrastructure::runtime::{
            cleanup::cleanup_runtime::CleanupRuntime,
            states::{
                process_state::ProcessState,
                runtime_state::RuntimeState,
            },
        },
    };

    use std::sync::Arc;

    // --------------------------------------------------
    // Test Helpers
    // --------------------------------------------------

    pub(crate) fn create_job(job_id: &str) -> Job {
        Job {
            id: job_id.to_string(),
            app: App {
                id: "app-123".to_string(),
                code_path: "/tmp/app".to_string(),
                command: "python app.py".to_string(),
                environment: vec![],
            },
            name: "test-job".to_string(),
            status: JobStatus::Stopped,
            resources: Resource {
                cpu: 1.0,
                memory: 512.0,
            },
        }
    }

    pub(crate) fn create_cleanup_runtime() -> (
        CleanupRuntime,
        Arc<RuntimeState>,
    ) {
        let runtime_state = Arc::new(RuntimeState::new());
        let cleanup = CleanupRuntime::new();

        (cleanup, runtime_state)
    }

    // --------------------------------------------------
    // Successful Cleanup Tests
    // --------------------------------------------------

    #[test]
    fn cleanup_removes_process() {
        let (cleanup, runtime_state) = create_cleanup_runtime();

        let job_id = "job-123";

        runtime_state.add_process(
            job_id.to_string(),
            ProcessState {
                program: "python".to_string(),
                args: vec!["app.py".to_string()],
                working_directory: Some("/tmp/app".to_string()),
                environment: vec![],
                pid: Some(1234),
            },
        );

        assert!(runtime_state.contains_process(job_id));

        cleanup
            .cleanup(&runtime_state, job_id.to_string())
            .unwrap();

        assert!(!runtime_state.contains_process(job_id));
    }

    #[test]
    fn cleanup_removes_stack() {
        let (cleanup, runtime_state) = create_cleanup_runtime();

        let job_id = "job-123";

        runtime_state.add_stack(
            job_id.to_string(),
            vec![0u8; 4096],
        );

        assert!(runtime_state.contains_stack(job_id));

        cleanup
            .cleanup(&runtime_state, job_id.to_string())
            .unwrap();

        assert!(!runtime_state.contains_stack(job_id));
    }

    #[test]
    fn cleanup_removes_process_and_stack() {
        let (cleanup, runtime_state) = create_cleanup_runtime();

        let job_id = "job-123";

        runtime_state.add_process(
            job_id.to_string(),
            ProcessState {
                program: "python".to_string(),
                args: vec!["app.py".to_string()],
                working_directory: Some("/tmp/app".to_string()),
                environment: vec![],
                pid: Some(1234),
            },
        );

        runtime_state.add_stack(
            job_id.to_string(),
            vec![0u8; 4096],
        );

        cleanup
            .cleanup(&runtime_state, job_id.to_string())
            .unwrap();

        assert!(!runtime_state.contains_process(job_id));
        assert!(!runtime_state.contains_stack(job_id));
    }

    #[test]
    fn cleanup_can_run_multiple_times() {
        let (cleanup, runtime_state) = create_cleanup_runtime();

        let job_id = "job-123";

        runtime_state.add_stack(
            job_id.to_string(),
            vec![0u8; 4096],
        );

        cleanup
            .cleanup(&runtime_state, job_id.to_string())
            .unwrap();

        cleanup
            .cleanup(&runtime_state, job_id.to_string())
            .unwrap();

        assert!(!runtime_state.contains_stack(job_id));
        assert!(!runtime_state.contains_process(job_id));
    }
}
