#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    use crate::{
        bootstrap::bootstrap_use_case::BootstrapUseCase,
        infrastructure::{
            code_repository::mock_code_repository::MockCodeRepository,
            logs_reader::mock_logs_reader::MockLogsReader,
            resource_manager::mock::mock_resource_manager::MockResourceManager,
            resource_reader::mock_resource_reader::MockResourceReader,
            runtime::mock::mock_runtime::MockRuntime,
            working_directory_manager::mock_working_directory_manager::MockWorkingDirectoryManager,
        },
    };

    type TestBootstrap = BootstrapUseCase<
        MockResourceManager,
        MockRuntime,
        MockCodeRepository,
        MockLogsReader,
        MockResourceReader,
        MockWorkingDirectoryManager,
    >;

    fn create_bootstrap() -> TestBootstrap {
        BootstrapUseCase::new(
            Arc::new(MockResourceManager::new()),
            Arc::new(MockRuntime::new()),
            Arc::new(MockCodeRepository::new()),
            Arc::new(MockLogsReader::new()),
            Arc::new(MockWorkingDirectoryManager::new()),
            Arc::new(MockResourceReader::new()),
        )
    }

    #[test]
    fn test_bootstrap_creates_all_use_cases() {
        let bootstrap = create_bootstrap();

        let _ = &bootstrap.start_job_use_case;
        let _ = &bootstrap.stop_job_use_case;
        let _ = &bootstrap.get_jobs_use_case;
        let _ = &bootstrap.get_job_logs_use_case;
        let _ = &bootstrap.get_job_resources_use_case;
        let _ = &bootstrap.clean_use_case;
    }

    #[test]
    fn test_bootstrap_shares_runtime_manager() {
        let bootstrap = create_bootstrap();

        assert!(Arc::ptr_eq(
            &bootstrap.start_job_use_case.runtime_manager,
            &bootstrap.stop_job_use_case.runtime_manager,
        ));

        assert!(Arc::ptr_eq(
            &bootstrap.start_job_use_case.runtime_manager,
            &bootstrap.get_jobs_use_case.runtime,
        ));

        assert!(Arc::ptr_eq(
            &bootstrap.start_job_use_case.runtime_manager,
            &bootstrap.clean_use_case.runtime,
        ));
    }

    #[test]
    fn test_bootstrap_shares_resource_manager() {
        let bootstrap = create_bootstrap();

        assert!(Arc::ptr_eq(
            &bootstrap.start_job_use_case.resource_manager,
            &bootstrap.stop_job_use_case.resource_manager,
        ));

        assert!(Arc::ptr_eq(
            &bootstrap.start_job_use_case.resource_manager,
            &bootstrap.clean_use_case.resource_manager,
        ));
    }

    #[test]
    fn test_bootstrap_shares_code_repository() {
        let bootstrap = create_bootstrap();

        assert!(Arc::ptr_eq(
            &bootstrap.start_job_use_case.code_repository,
            &bootstrap.stop_job_use_case.code_repo,
        ));

        assert!(Arc::ptr_eq(
            &bootstrap.start_job_use_case.code_repository,
            &bootstrap.clean_use_case.code_repository,
        ));
    }

    #[test]
    fn test_bootstrap_shares_directory_manager() {
        let bootstrap = create_bootstrap();

        assert!(Arc::ptr_eq(
            &bootstrap.stop_job_use_case.directory_manager,
            &bootstrap.get_job_logs_use_case.directory_manager,
        ));
    }

    #[test]
    fn test_bootstrap_shares_logs_reader() {
        let bootstrap = create_bootstrap();

        assert_eq!(
            Arc::strong_count(&bootstrap.get_job_logs_use_case.logs_reader),
            1,
        );
    }

    #[test]
    fn test_bootstrap_shares_resource_reader() {
        let bootstrap = create_bootstrap();

        assert_eq!(
            Arc::strong_count(&bootstrap.get_job_resources_use_case.resource_reader),
            1,
        );
    }
}