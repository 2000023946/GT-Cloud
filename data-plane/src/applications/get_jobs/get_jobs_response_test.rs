
#[cfg(test)]
mod tests {
    use crate::applications::get_jobs::get_jobs_response::{GetJobsError, GetJobsResponse};

use super::*;

    #[test]
    fn create_success_returns_jobs() {
        let jobs = vec![
            "job-1".to_string(),
            "job-2".to_string(),
        ];

        let response = GetJobsResponse::create_success(jobs.clone());

        assert!(!response.is_error);
        assert_eq!(response.jobs, jobs);
        assert_eq!(response.message, "Jobs successfully retrieved!");
        assert!(response.error.is_none());
    }

    #[test]
    fn create_success_with_empty_jobs() {
        let response = GetJobsResponse::create_success(vec![]);

        assert!(!response.is_error);
        assert!(response.jobs.is_empty());
        assert_eq!(response.message, "Jobs successfully retrieved!");
        assert!(response.error.is_none());
    }

    #[test]
    fn create_error_returns_error_response() {
        let response = GetJobsResponse::create_error(
            GetJobsError::RuntimeRetrievalFailed(
                "Runtime unavailable".to_string(),
            ),
        );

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
    }

    #[test]
    fn create_error_preserves_empty_error_message() {
        let response = GetJobsResponse::create_error(
            GetJobsError::RuntimeRetrievalFailed(String::new()),
        );

        assert!(response.is_error);
        assert!(response.jobs.is_empty());
        assert_eq!(response.message, "Failed to retrieve jobs: ");

        assert!(matches!(
            response.error,
            Some(GetJobsError::RuntimeRetrievalFailed(message))
                if message.is_empty()
        ));
    }
}
