#[cfg(test)]
mod tests {
    use crate::applications::get_jobs::get_jobs_response::GetJobsResponse;

use super::*;

    #[test]
    fn test_success_response() {
        let jobs = vec![
            "job-1".to_string(),
            "job-2".to_string(),
        ];

        let response = GetJobsResponse::success(jobs);

        assert!(!response.is_error);
        assert!(response.message.is_empty());
        assert_eq!(response.jobs.len(), 2);
        assert_eq!(response.jobs[0], "job-1");
        assert_eq!(response.jobs[1], "job-2");
    }

    #[test]
    fn test_success_response_with_empty_jobs() {
        let response = GetJobsResponse::success(vec![]);

        assert!(!response.is_error);
        assert!(response.message.is_empty());
        assert!(response.jobs.is_empty());
    }

    #[test]
    fn test_error_response() {
        let message = "Failed to retrieve jobs".to_string();

        let response = GetJobsResponse::error(message.clone());

        assert!(response.is_error);
        assert_eq!(response.message, message);
        assert!(response.jobs.is_empty());
    }
}