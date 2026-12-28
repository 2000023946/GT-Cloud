
#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{
        applications::get_jobs::{get_jobs_response::GetJobsError, get_jobs_use_case::GetJobsUseCase}, infrastructure::runtime::mock::mock_runtime::MockRuntime,
    };

    #[test]
    fn execute_succeeds_when_jobs_are_retrieved() {
        let runtime = Arc::new(MockRuntime::new());

        runtime.set_get_jobs_results(vec![
            Ok(vec![
                "job-1".to_string(),
                "job-2".to_string(),
            ]),
        ]);

        let use_case = GetJobsUseCase::new(Arc::clone(&runtime));

        let response = use_case.execute();

        assert!(!response.is_error);
        assert_eq!(
            response.jobs,
            vec!["job-1".to_string(), "job-2".to_string()]
        );
        assert_eq!(response.message, "Jobs successfully retrieved!");
        assert!(response.error.is_none());

        assert_eq!(*runtime.get_jobs_calls.borrow(), 1);
    }

    #[test]
    fn execute_succeeds_when_no_jobs_exist() {
        let runtime = Arc::new(MockRuntime::new());

        runtime.set_get_jobs_results(vec![Ok(vec![])]);

        let use_case = GetJobsUseCase::new(Arc::clone(&runtime));

        let response = use_case.execute();

        assert!(!response.is_error);
        assert!(response.jobs.is_empty());
        assert!(response.error.is_none());

        assert_eq!(*runtime.get_jobs_calls.borrow(), 1);
    }

    #[test]
    fn execute_fails_when_runtime_retrieval_fails() {
        let runtime = Arc::new(MockRuntime::new());

        runtime.set_get_jobs_results(vec![
            Err("Runtime unavailable".to_string()),
        ]);

        let use_case = GetJobsUseCase::new(Arc::clone(&runtime));

        let response = use_case.execute();

        assert!(response.is_error);
        assert!(response.jobs.is_empty());
        assert_eq!(
            response.message,
            "Failed to retrieve jobs: Runtime unavailable"
        );

        assert!(matches!(
            response.error,
            Some(GetJobsError::RuntimeRetrievalFailed(message))
                if message == "Runtime unavailable"
        ));

        assert_eq!(*runtime.get_jobs_calls.borrow(), 1);
    }

    #[test]
    fn execute_uses_queued_results_in_order() {
        let runtime = Arc::new(MockRuntime::new());

        runtime.set_get_jobs_results(vec![
            Err("Temporary failure".to_string()),
            Ok(vec!["job-1".to_string()]),
        ]);

        let use_case = GetJobsUseCase::new(Arc::clone(&runtime));

        let first_response = use_case.execute();
        let second_response = use_case.execute();

        assert!(first_response.is_error);
        assert_eq!(first_response.jobs.len(), 0);

        assert!(!second_response.is_error);
        assert_eq!(second_response.jobs, vec!["job-1".to_string()]);

        assert_eq!(*runtime.get_jobs_calls.borrow(), 2);
    }
}
