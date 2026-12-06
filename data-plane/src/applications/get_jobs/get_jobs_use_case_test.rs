#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        applications::get_jobs::get_jobs_use_case::GetJobsUseCase,
        domain::job::Job,
        ports::runtime::Runtime,
    };
    use std::sync::Arc;

    struct MockRuntime {
        result: Result<Vec<String>, String>,
    }

    impl Runtime for MockRuntime {
        fn configure(&self, _job: &Job) -> Result<(), String> {
            Ok(())
        }

        fn get_pid(&self, _job: &Job) -> Result<u32, String> {
            Ok(1)
        }

        fn start(&self, _job: &Job) -> Result<(), String> {
            Ok(())
        }

        fn stop(&self, _job_id: String) -> Result<(), String> {
            Ok(())
        }

        fn cleanup(&self, _job_id: String) -> Result<(), String> {
            Ok(())
        }

        fn get_jobs(&self) -> Result<Vec<String>, String> {
            self.result.clone()
        }
    }

    #[test]
    fn test_execute_success() {
        let runtime = Arc::new(MockRuntime {
            result: Ok(vec![
                "job-1".to_string(),
                "job-2".to_string(),
            ]),
        });

        let use_case = GetJobsUseCase::new(runtime);

        let response = use_case.execute();

        assert!(!response.is_error);
        assert!(response.message.is_empty());
        assert_eq!(response.jobs.len(), 2);
        assert_eq!(response.jobs[0], "job-1");
        assert_eq!(response.jobs[1], "job-2");
    }

    #[test]
    fn test_execute_empty_jobs() {
        let runtime = Arc::new(MockRuntime {
            result: Ok(vec![]),
        });

        let use_case = GetJobsUseCase::new(runtime);

        let response = use_case.execute();

        assert!(!response.is_error);
        assert!(response.message.is_empty());
        assert!(response.jobs.is_empty());
    }

    #[test]
    fn test_execute_runtime_error() {
        let runtime = Arc::new(MockRuntime {
            result: Err("Failed to retrieve jobs".to_string()),
        });

        let use_case = GetJobsUseCase::new(runtime);

        let response = use_case.execute();

        assert!(response.is_error);
        assert_eq!(response.message, "Failed to retrieve jobs");
        assert!(response.jobs.is_empty());
    }
}