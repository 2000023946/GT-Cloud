#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        applications::get_job_resources::{
            get_job_resources_request::GetJobResourcesRequest,
            get_job_resources_use_case::GetJobResourcesUseCase,
        },
        domain::job::Job,
        ports::resource_manager::ResourceManager,
    };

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

    #[test]
    fn test_execute_returns_unsupported() {
        let use_case = GetJobResourcesUseCase {
            resource_manager: MockResourceManager,
        };

        let request = GetJobResourcesRequest {
            job_id: "job-123".to_string(),
        };

        let response = use_case.execute(request);

        assert!(response.is_error);
        assert!(response.message.contains("not supported"));
    }
}
