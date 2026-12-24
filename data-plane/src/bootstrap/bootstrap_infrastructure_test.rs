
#[cfg(test)]
mod tests {
    use super::*;
    use crate::bootstrap::bootstrap_infratructure::BootstrapInfrastructure;
    use std::sync::Arc;

    #[test]
    fn test_new() {
        let bootstrap = BootstrapInfrastructure::new();

        assert!(Arc::strong_count(&bootstrap.runtime()) > 0);
        assert!(Arc::strong_count(&bootstrap.resource_manager()) > 0);
        assert!(Arc::strong_count(&bootstrap.code_repository()) > 0);
        assert!(Arc::strong_count(&bootstrap.logs_reader()) > 0);
        assert!(Arc::strong_count(&bootstrap.working_directory_manager()) > 0);
    }

    #[test]
    fn test_runtime() {
        let bootstrap = BootstrapInfrastructure::new();

        let runtime = bootstrap.runtime();

        assert!(Arc::ptr_eq(&runtime, &bootstrap.runtime()));
    }

    #[test]
    fn test_resource_manager() {
        let bootstrap = BootstrapInfrastructure::new();

        let resource_manager = bootstrap.resource_manager();

        assert!(Arc::ptr_eq(
            &resource_manager,
            &bootstrap.resource_manager()
        ));
    }

    #[test]
    fn test_code_repository() {
        let bootstrap = BootstrapInfrastructure::new();

        let code_repository = bootstrap.code_repository();

        assert!(Arc::ptr_eq(
            &code_repository,
            &bootstrap.code_repository()
        ));
    }

    #[test]
    fn test_logs_reader() {
        let bootstrap = BootstrapInfrastructure::new();

        let logs_reader = bootstrap.logs_reader();

        assert!(Arc::ptr_eq(
            &logs_reader,
            &bootstrap.logs_reader()
        ));
    }

    #[test]
    fn test_working_directory_manager() {
        let bootstrap = BootstrapInfrastructure::new();

        let manager = bootstrap.working_directory_manager();

        assert_eq!(manager.root, "/app/GT-Cloud");
        assert!(Arc::ptr_eq(
            &manager,
            &bootstrap.working_directory_manager()
        ));
    }
}
