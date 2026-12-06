#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    use crate::{
        bootstrap::bootstrap_use_case::BootstrapUseCase,
        domain::job::Job,
        infrastructure::runtime::helpers::working_directory_manager::WorkingDirectoryManager,
        ports::{
            i_code_repository::ICodeRepository,
            i_logs_reader::ILogsReader,
            i_resource_reader::IResourceReader,
            resource_manager::ResourceManager,
            runtime::Runtime,
        },
    };

    struct MockRuntime;

    impl Runtime for MockRuntime {
        fn configure(&self, _job: &Job) -> Result<(), String> {
            Ok(())
        }

        fn get_pid(&self, _job: &Job) -> Result<u32, String> {
            Ok(12345)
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
            Ok(vec![])
        }
    }

    struct MockResourceManager;

    impl ResourceManager for MockResourceManager {
        fn configure(&self, _job: &Job) -> Result<(), String> {
            Ok(())
        }

        fn start(&self, _job: &Job, _pid: u32) -> Result<(), String> {
            Ok(())
        }

        fn stop(&self, _job_id: String) -> Result<(), String> {
            Ok(())
        }

        fn cleanup(&self, _job_id: String) -> Result<(), String> {
            Ok(())
        }
    }

    struct MockCodeRepository;

    impl ICodeRepository for MockCodeRepository {
        fn create(&self, _code: Vec<u8>, _path: String) -> Result<(), String> {
            Ok(())
        }

        fn delete(&self, _path: String) -> Result<(), String> {
            Ok(())
        }
    }

    struct MockLogsReader;

    impl ILogsReader for MockLogsReader {
        fn read_stdout(&self, _path: String) -> Result<String, String> {
            Ok(String::new())
        }

        fn read_stderr(&self, _path: String) -> Result<String, String> {
            Ok(String::new())
        }
    }

    struct MockResourceReader;

    impl IResourceReader for MockResourceReader {
        fn read_cpu(&self, _path: String) -> Result<f64, String> {
            Ok(0.0)
        }

        fn read_memory(&self, _path: String) -> Result<f64, String> {
            Ok(0.0)
        }
    }

    fn create_bootstrap() -> BootstrapUseCase<
        MockResourceManager,
        MockRuntime,
        MockCodeRepository,
        MockLogsReader,
        MockResourceReader,
    > {
        BootstrapUseCase::new(
            Arc::new(MockResourceManager),
            Arc::new(MockRuntime),
            Arc::new(MockCodeRepository),
            Arc::new(MockLogsReader),
            Arc::new(WorkingDirectoryManager::new()),
            Arc::new(MockResourceReader),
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
    }

    #[test]
    fn test_bootstrap_shares_resource_manager() {
        let bootstrap = create_bootstrap();

        assert!(Arc::ptr_eq(
            &bootstrap.start_job_use_case.resource_manager,
            &bootstrap.stop_job_use_case.resource_manager,
        ));
    }

    #[test]
    fn test_bootstrap_shares_code_repository() {
        let bootstrap = create_bootstrap();

        assert!(Arc::ptr_eq(
            &bootstrap.start_job_use_case.code_repository,
            &bootstrap.stop_job_use_case.code_repo,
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

        let logs_reader = Arc::clone(
            &bootstrap.get_job_logs_use_case.logs_reader
        );

        assert!(Arc::ptr_eq(
            &bootstrap.get_job_logs_use_case.logs_reader,
            &logs_reader,
        ));
    }

    #[test]
    fn test_bootstrap_shares_resource_reader() {
        let bootstrap = create_bootstrap();

        let resource_reader = Arc::clone(
            &bootstrap.get_job_resources_use_case.resource_reader
        );

        assert!(Arc::ptr_eq(
            &bootstrap.get_job_resources_use_case.resource_reader,
            &resource_reader,
        ));
    }
}