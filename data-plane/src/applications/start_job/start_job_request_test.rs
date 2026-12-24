
#[cfg(test)]
mod tests {
    use crate::applications::start_job::start_job_request::StartJobRequest;

use super::*;

    #[test]
    fn test_new_start_job_request() {
        let request = StartJobRequest::new(
            "job-001".to_string(),
            "test-job".to_string(),
            2.0,
            512.0,
            "/tmp/app".to_string(),
            vec![1, 2, 3],
            "python main.py".to_string(),
            vec![],
        )
        .expect("Request creation should succeed");

        assert_eq!(request.id, "job-001");
        assert_eq!(request.name, "test-job");
        assert_eq!(request.cpu, 2.0);
        assert_eq!(request.memory, 512.0);
        assert_eq!(request.path, "/tmp/app");
        assert_eq!(request.file, vec![1, 2, 3]);
        assert_eq!(request.command, "python main.py");
        assert!(request.environment.is_empty());
    }

    #[test]
    fn test_new_request_with_environment() {
        let environment = vec![
            ("PORT".to_string(), "8080".to_string()),
            ("MODE".to_string(), "production".to_string()),
        ];

        let request = StartJobRequest::new(
            "job-002".to_string(),
            "environment-test".to_string(),
            2.0,
            512.0,
            "/tmp/app".to_string(),
            vec![1, 2, 3],
            "python main.py".to_string(),
            environment.clone(),
        )
        .expect("Request creation should succeed");

        assert_eq!(request.environment, environment);
    }

    #[test]
    fn test_empty_id() {
        let result = StartJobRequest::new(
            "".to_string(),
            "test-job".to_string(),
            2.0,
            512.0,
            "/tmp/app".to_string(),
            vec![1],
            "python main.py".to_string(),
            vec![],
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_empty_name() {
        let result = StartJobRequest::new(
            "job-001".to_string(),
            "".to_string(),
            2.0,
            512.0,
            "/tmp/app".to_string(),
            vec![1],
            "python main.py".to_string(),
            vec![],
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_empty_path() {
        let result = StartJobRequest::new(
            "job-001".to_string(),
            "test-job".to_string(),
            2.0,
            512.0,
            "".to_string(),
            vec![1],
            "python main.py".to_string(),
            vec![],
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_empty_file() {
        let result = StartJobRequest::new(
            "job-001".to_string(),
            "test-job".to_string(),
            2.0,
            512.0,
            "/tmp/app".to_string(),
            vec![],
            "python main.py".to_string(),
            vec![],
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_zero_cpu() {
        let result = StartJobRequest::new(
            "job-001".to_string(),
            "test-job".to_string(),
            0.0,
            512.0,
            "/tmp/app".to_string(),
            vec![1],
            "python main.py".to_string(),
            vec![],
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_zero_memory() {
        let result = StartJobRequest::new(
            "job-001".to_string(),
            "test-job".to_string(),
            2.0,
            0.0,
            "/tmp/app".to_string(),
            vec![1],
            "python main.py".to_string(),
            vec![],
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_empty_command() {
        let result = StartJobRequest::new(
            "job-001".to_string(),
            "test-job".to_string(),
            2.0,
            512.0,
            "/tmp/app".to_string(),
            vec![1],
            "".to_string(),
            vec![],
        );

        assert!(result.is_err());
    }
}
