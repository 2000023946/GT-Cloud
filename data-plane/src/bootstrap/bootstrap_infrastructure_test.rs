#[cfg(test)]
mod tests {
    use super::*;
    use crate::bootstrap::{bootstrap_infratructure::BootstrapInfrastructure, i_bootstrap::IBootstrap};

    #[test]
    fn test_new() {
        let bootstrap = BootstrapInfrastructure::new();

        assert!(bootstrap.runtime() as *const _ != std::ptr::null());
        assert!(bootstrap.resource_manager() as *const _ != std::ptr::null());
        assert!(bootstrap.code_repository() as *const _ != std::ptr::null());
        assert!(bootstrap.logs_reader() as *const _ != std::ptr::null());
        assert!(bootstrap.working_directory_manager() as *const _ != std::ptr::null());
    }

    #[test]
    fn test_runtime() {
        let bootstrap = BootstrapInfrastructure::new();
        let runtime = bootstrap.runtime();

        assert!(std::ptr::eq(runtime, bootstrap.runtime()));
    }

    #[test]
    fn test_resource_manager() {
        let bootstrap = BootstrapInfrastructure::new();
        let resource_manager = bootstrap.resource_manager();

        assert!(std::ptr::eq(resource_manager, bootstrap.resource_manager()));
    }

    #[test]
    fn test_code_repository() {
        let bootstrap = BootstrapInfrastructure::new();
        let code_repository = bootstrap.code_repository();

        assert!(std::ptr::eq(code_repository, bootstrap.code_repository()));
    }

    #[test]
    fn test_logs_reader() {
        let bootstrap = BootstrapInfrastructure::new();
        let logs_reader = bootstrap.logs_reader();

        assert!(std::ptr::eq(logs_reader, bootstrap.logs_reader()));
    }

    #[test]
    fn test_working_directory_manager() {
        let bootstrap = BootstrapInfrastructure::new();
        let manager = bootstrap.working_directory_manager();

        assert_eq!(manager.root, "/tmp/working_directory");
    }
}