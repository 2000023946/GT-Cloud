
use crate::{
    infrastructure::{
        cgroups_os_adapter::mock_cgroups_os_adapter::MockCgroupOsAdapter, job_fixtures::job_fixtures::JobFixtures, resource_manager::resource_manager_facade::ResourceManagerFacade,
    }, ports::{
        i_job_fixtures::IJobFixtures,
        resource_manager::{ResourceManager, ResourceManagerError},
    },
};

fn create_facade() -> ResourceManagerFacade<MockCgroupOsAdapter, crate::infrastructure::resource_path_manager::resource_path_manager::ResourcePathManager> {
    ResourceManagerFacade::with_adapter(
        "/sys/fs/cgroup/gt-cloud".to_string(),
        MockCgroupOsAdapter::new(),
    )
    .unwrap()
}

#[test]
fn configure_succeeds() {
    let facade = create_facade();
    let fixtures = JobFixtures;
    let job = fixtures.valid_job();

    let result = facade.configure(&job);

    assert!(result.is_ok());
}

#[test]
fn start_fails_when_allocation_does_not_exist() {
    let facade = create_facade();
    let fixtures = JobFixtures;
    let job = fixtures.valid_job();

    let result = facade.start(&job, 1234);

    assert!(matches!(
        result,
        Err(ResourceManagerError::StartFailed(_))
    ));
}

#[test]
fn configure_then_start_succeeds() {
    let facade = create_facade();
    let fixtures = JobFixtures;
    let job = fixtures.valid_job();

    facade.configure(&job).unwrap();

    let result = facade.start(&job, 1234);

    assert!(result.is_ok());
}

#[test]
fn configure_start_then_stop_succeeds() {
    let facade = create_facade();
    let fixtures = JobFixtures;
    let job = fixtures.valid_job();

    facade.configure(&job).unwrap();
    facade.start(&job, 1234).unwrap();

    let result = facade.stop(job.id.clone());

    assert!(result.is_ok());
}

#[test]
fn stop_succeeds_when_allocation_does_not_exist() {
    let facade = create_facade();
    let fixtures = JobFixtures;
    let job = fixtures.valid_job();

    let result = facade.stop(job.id);

    assert!(result.is_ok());
}

#[test]
fn configure_can_update_existing_allocation() {
    let facade = create_facade();
    let fixtures = JobFixtures;
    let job = fixtures.valid_job();

    let first_result = facade.configure(&job);
    let second_result = facade.configure(&job);

    assert!(first_result.is_ok());
    assert!(second_result.is_ok());
}
