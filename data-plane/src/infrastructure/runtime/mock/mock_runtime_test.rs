
#[cfg(test)]
mod tests {
    use crate::{
        domain::job::job::Job, infrastructure::runtime::{
            mock::mock_runtime::MockRuntime, start_runtime::start_runtime::StartRuntimeError, stop_runtime::stop_runtime::StopRuntimeError,
        }, ports::runtime::{Runtime, RuntimeError},
    };

    fn create_job() -> Job {
        Job::new(
            "job-1".to_string(),
            "Test Job".to_string(),
            1.0,
            512.0,
            "/tmp/job-1".to_string(),
            "echo hello".to_string(),
            vec![],
        )
        .unwrap()
    }

    // CONFIGURE

    #[test]
    fn configure_succeeds() {
        let mock = MockRuntime::new();
        let job = create_job();

        assert!(mock.configure(&job).is_ok());
        assert_eq!(*mock.configure_calls.borrow(), 1);
    }

    #[test]
    fn configure_fails() {
        let mock = MockRuntime::new();
        let job = create_job();

        mock.set_configure_results(vec![
            Err(RuntimeError::Start(
                StartRuntimeError::ProcessStateNotFound,
            )),
        ]);

        let result = mock.configure(&job);

        assert!(matches!(
            result,
            Err(RuntimeError::Start(
                StartRuntimeError::ProcessStateNotFound
            ))
        ));
        assert_eq!(*mock.configure_calls.borrow(), 1);
    }

    // GET PID

    #[test]
    fn get_pid_succeeds() {
        let mock = MockRuntime::new();
        let job = create_job();

        assert_eq!(mock.get_pid(&job).unwrap(), 1234);
        assert_eq!(*mock.get_pid_calls.borrow(), 1);
    }

    #[test]
    fn get_pid_fails() {
        let mock = MockRuntime::new();
        let job = create_job();

        mock.set_get_pid_results(vec![
            Err("PID retrieval failed".to_string()),
        ]);

        let result = mock.get_pid(&job);

        assert_eq!(result.unwrap_err(), "PID retrieval failed");
        assert_eq!(*mock.get_pid_calls.borrow(), 1);
    }

    // START

    #[test]
    fn start_succeeds() {
        let mock = MockRuntime::new();
        let job = create_job();

        assert!(mock.start(&job).is_ok());
        assert_eq!(*mock.start_calls.borrow(), 1);
    }

    #[test]
    fn start_fails() {
        let mock = MockRuntime::new();
        let job = create_job();

        mock.set_start_results(vec![
            Err(RuntimeError::Start(
                StartRuntimeError::ProcessStateNotFound,
            )),
        ]);

        let result = mock.start(&job);

        assert!(matches!(
            result,
            Err(RuntimeError::Start(
                StartRuntimeError::ProcessStateNotFound
            ))
        ));
        assert_eq!(*mock.start_calls.borrow(), 1);
    }

    // STOP

    #[test]
    fn stop_succeeds() {
        let mock = MockRuntime::new();

        assert!(mock.stop("job-1".to_string()).is_ok());
        assert_eq!(*mock.stop_calls.borrow(), 1);
    }

    #[test]
    fn stop_fails() {
        let mock = MockRuntime::new();

        mock.set_stop_results(vec![
            Err(RuntimeError::Stop(
                StopRuntimeError::ProcessNotFound("job-1".to_string()),
            )),
        ]);

        let result = mock.stop("job-1".to_string());

        assert!(matches!(
            result,
            Err(RuntimeError::Stop(
                StopRuntimeError::ProcessNotFound(id)
            )) if id == "job-1"
        ));
        assert_eq!(*mock.stop_calls.borrow(), 1);
    }

    // CLEANUP

    #[test]
    fn cleanup_succeeds() {
        let mock = MockRuntime::new();

        assert!(mock.cleanup("job-1".to_string()).is_ok());
        assert_eq!(*mock.cleanup_calls.borrow(), 1);
    }

    #[test]
    fn cleanup_fails() {
        let mock = MockRuntime::new();

        mock.set_cleanup_results(vec![
            Err("Cleanup failed".to_string()),
        ]);

        let result = mock.cleanup("job-1".to_string());

        assert_eq!(result.unwrap_err(), "Cleanup failed");
        assert_eq!(*mock.cleanup_calls.borrow(), 1);
    }

    // GET JOBS

    #[test]
    fn get_jobs_succeeds() {
        let mock = MockRuntime::new();

        mock.set_get_jobs_results(vec![
            Ok(vec![
                "job-1".to_string(),
                "job-2".to_string(),
            ]),
        ]);

        let result = mock.get_jobs().unwrap();

        assert_eq!(
            result,
            vec!["job-1".to_string(), "job-2".to_string()]
        );
        assert_eq!(*mock.get_jobs_calls.borrow(), 1);
    }

    #[test]
    fn get_jobs_fails() {
        let mock = MockRuntime::new();

        mock.set_get_jobs_results(vec![
            Err("Unable to retrieve jobs".to_string()),
        ]);

        let result = mock.get_jobs();

        assert_eq!(result.unwrap_err(), "Unable to retrieve jobs");
        assert_eq!(*mock.get_jobs_calls.borrow(), 1);
    }

    // RESULT QUEUE BEHAVIOR

    #[test]
    fn configure_uses_results_in_order() {
        let mock = MockRuntime::new();
        let job = create_job();

        mock.set_configure_results(vec![
            Err(RuntimeError::Start(
                StartRuntimeError::ProcessStateNotFound,
            )),
            Ok(()),
        ]);

        assert!(mock.configure(&job).is_err());
        assert!(mock.configure(&job).is_ok());

        assert_eq!(*mock.configure_calls.borrow(), 2);
    }

    #[test]
    fn start_uses_results_in_order() {
        let mock = MockRuntime::new();
        let job = create_job();

        mock.set_start_results(vec![
            Err(RuntimeError::Start(
                StartRuntimeError::ProcessStateNotFound,
            )),
            Ok(()),
        ]);

        assert!(mock.start(&job).is_err());
        assert!(mock.start(&job).is_ok());

        assert_eq!(*mock.start_calls.borrow(), 2);
    }

    #[test]
    fn get_pid_uses_results_in_order() {
        let mock = MockRuntime::new();
        let job = create_job();

        mock.set_get_pid_results(vec![
            Err("PID unavailable".to_string()),
            Ok(5678),
        ]);

        assert!(mock.get_pid(&job).is_err());
        assert_eq!(mock.get_pid(&job).unwrap(), 5678);

        assert_eq!(*mock.get_pid_calls.borrow(), 2);
    }
}
