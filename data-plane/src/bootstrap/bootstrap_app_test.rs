
#[cfg(test)]
mod tests {
    use crate::bootstrap::bootstrap_app::BootstrapApp;

use super::*;
    use std::sync::Arc;

    #[test]
    fn test_new() {
        let app = BootstrapApp::new();

        assert!(Arc::strong_count(&app.infrastructure().runtime()) > 0);
        assert!(Arc::strong_count(&app.infrastructure().resource_manager()) > 0);
        assert!(Arc::strong_count(&app.infrastructure().code_repository()) > 0);
        assert!(Arc::strong_count(&app.infrastructure().logs_reader()) > 0);
        assert!(
            Arc::strong_count(&app.infrastructure().working_directory_manager()) > 0
        );
    }

    #[test]
    fn test_infrastructure() {
        let app = BootstrapApp::new();

        assert!(std::ptr::eq(
            app.infrastructure(),
            &*app.infrastructure()
        ));
    }

    #[test]
    fn test_use_cases() {
        let app = BootstrapApp::new();

        assert!(std::ptr::eq(
            app.use_cases(),
            &*app.use_cases()
        ));
    }

    #[test]
    fn test_infrastructure_dependencies_are_shared() {
        let app = BootstrapApp::new();

        assert!(Arc::ptr_eq(
            &app.infrastructure().runtime(),
            &app.infrastructure().runtime()
        ));

        assert!(Arc::ptr_eq(
            &app.infrastructure().resource_manager(),
            &app.infrastructure().resource_manager()
        ));

        assert!(Arc::ptr_eq(
            &app.infrastructure().code_repository(),
            &app.infrastructure().code_repository()
        ));

        assert!(Arc::ptr_eq(
            &app.infrastructure().logs_reader(),
            &app.infrastructure().logs_reader()
        ));

        assert!(Arc::ptr_eq(
            &app.infrastructure().working_directory_manager(),
            &app.infrastructure().working_directory_manager()
        ));
    }
}
