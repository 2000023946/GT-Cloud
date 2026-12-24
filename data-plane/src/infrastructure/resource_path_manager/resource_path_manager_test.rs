use crate::{
    domain::globals::globals::GT_CLOUD_CGROUP,
    infrastructure::resource_path_manager::resource_path_manager::ResourcePathManager,
    ports::i_resource_path_manager::IResourcePathManager,
};

#[test]
fn get_path_returns_expected_path() {
    let manager = ResourcePathManager::new();

    let result = manager.get_path("job-123");

    assert_eq!(result, format!("{}/job-123", GT_CLOUD_CGROUP.trim_end_matches('/')));
}

#[test]
fn get_path_handles_job_id_correctly() {
    let manager = ResourcePathManager::new();

    let result = manager.get_path("test-job");

    assert_eq!(result, format!("{}/test-job", GT_CLOUD_CGROUP.trim_end_matches('/')));
}