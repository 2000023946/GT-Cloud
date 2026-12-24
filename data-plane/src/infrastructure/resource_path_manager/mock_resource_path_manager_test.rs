
use crate::{
    infrastructure::resource_path_manager::mock_resource_path_manager::MockResourcePathManager,
    ports::i_resource_path_manager::IResourcePathManager,
};

#[test]
fn get_path_returns_expected_mock_path() {
    let manager = MockResourcePathManager;

    let result = manager.get_path("job-123");

    assert_eq!(result, "/mock/gt-cloud/job-123");
}

#[test]
fn get_path_works_with_different_job_ids() {
    let manager = MockResourcePathManager;

    let result = manager.get_path("job-456");

    assert_eq!(result, "/mock/gt-cloud/job-456");
}
