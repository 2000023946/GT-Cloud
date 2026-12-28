
#[cfg(test)]
mod tests {
    use crate::{
        infrastructure::{
            job_fixtures::job_fixtures::JobFixtures, resource_manager::mock::mock_resource_manager::MockResourceManager,
        }, ports::{
            i_job_fixtures::IJobFixtures,
            resource_manager::{ResourceManager, ResourceManagerError},
        },
    };

    fn create_job() -> crate::domain::job::Job {
        let fixtures = JobFixtures;
        fixtures.valid_job()
    }

    fn create_error() -> ResourceManagerError {
        ResourceManagerError::StateLockPoisoned(
            "Test error".to_string(),
        )
    }

    // CONFIGURE

    #[test]
    fn configure_succeeds() {
        let mock = MockResourceManager::new();
        let job = create_job();

        assert!(mock.configure(&job).is_ok());
        assert_eq!(*mock.configure_calls.borrow(), 1);
    }

    #[test]
    fn configure_fails() {
        let mock = MockResourceManager::new();
        let job = create_job();

        mock.set_configure_results(vec![Err(create_error())]);

        let result = mock.configure(&job);

        assert!(matches!(
            result,
            Err(ResourceManagerError::StateLockPoisoned(message))
                if message == "Test error"
        ));
        assert_eq!(*mock.configure_calls.borrow(), 1);
    }

    // START

    #[test]
    fn start_succeeds() {
        let mock = MockResourceManager::new();
        let job = create_job();

        assert!(mock.start(&job, 1234).is_ok());
        assert_eq!(*mock.start_calls.borrow(), 1);
    }

    #[test]
    fn start_fails() {
        let mock = MockResourceManager::new();
        let job = create_job();

        mock.set_start_results(vec![Err(create_error())]);

        let result = mock.start(&job, 1234);

        assert!(matches!(
            result,
            Err(ResourceManagerError::StateLockPoisoned(message))
                if message == "Test error"
        ));
        assert_eq!(*mock.start_calls.borrow(), 1);
    }

    // STOP

    #[test]
    fn stop_succeeds() {
        let mock = MockResourceManager::new();

        assert!(mock.stop("job-1".to_string()).is_ok());
        assert_eq!(*mock.stop_calls.borrow(), 1);
    }

    #[test]
    fn stop_fails() {
        let mock = MockResourceManager::new();

        mock.set_stop_results(vec![Err(create_error())]);

        let result = mock.stop("job-1".to_string());

        assert!(matches!(
            result,
            Err(ResourceManagerError::StateLockPoisoned(message))
                if message == "Test error"
        ));
        assert_eq!(*mock.stop_calls.borrow(), 1);
    }

    // RESULT QUEUE BEHAVIOR

    #[test]
    fn configure_uses_results_in_order() {
        let mock = MockResourceManager::new();
        let job = create_job();

        mock.set_configure_results(vec![
            Err(create_error()),
            Ok(()),
        ]);

        assert!(mock.configure(&job).is_err());
        assert!(mock.configure(&job).is_ok());

        assert_eq!(*mock.configure_calls.borrow(), 2);
    }

    #[test]
    fn start_uses_results_in_order() {
        let mock = MockResourceManager::new();
        let job = create_job();

        mock.set_start_results(vec![
            Err(create_error()),
            Ok(()),
        ]);

        assert!(mock.start(&job, 1234).is_err());
        assert!(mock.start(&job, 1234).is_ok());

        assert_eq!(*mock.start_calls.borrow(), 2);
    }

    #[test]
    fn stop_uses_results_in_order() {
        let mock = MockResourceManager::new();

        mock.set_stop_results(vec![
            Err(create_error()),
            Ok(()),
        ]);

        assert!(mock.stop("job-1".to_string()).is_err());
        assert!(mock.stop("job-1".to_string()).is_ok());

        assert_eq!(*mock.stop_calls.borrow(), 2);
    }
}
