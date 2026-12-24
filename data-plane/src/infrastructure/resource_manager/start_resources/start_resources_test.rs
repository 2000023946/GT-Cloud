
use crate::{
    domain::job::Job, infrastructure::{
        cgroups_os_adapter::mock_cgroups_os_adapter::MockCgroupOsAdapter, job_fixtures::job_fixtures::JobFixtures, resource_manager::{
            start_resources::start_resources::{StartResources, StartResourcesError},
            states::{
                resource_allocation::ResourceAllocation,
                resource_manager_state::ResourceManagerState,
            },
        },
    }, ports::i_job_fixtures::IJobFixtures,
};

fn create_state() -> ResourceManagerState {
    ResourceManagerState::default()
}

fn create_state_with_allocation() -> (ResourceManagerState, Job) {
    let fixtures = JobFixtures;
    let mut state = create_state();
    let job = fixtures.valid_job();

    state.allocations.insert(
        job.id.clone(),
        ResourceAllocation {
            cpu: job.resources.cpu,
            memory: job.resources.memory,
            resource_path: format!("/sys/fs/cgroup/gt-cloud/{}", job.id),
        },
    );

    (state, job)
}

#[test]
fn start_succeeds() {
    let (state, job) = create_state_with_allocation();

    let start = StartResources {
        os_adapter: MockCgroupOsAdapter::default(),
    };

    let result = start.start(&state, &job, 1234);

    assert!(result.is_ok());
}

#[test]
fn start_fails_when_allocation_does_not_exist() {
    let fixtures = JobFixtures;
    let state = create_state();
    let job = fixtures.valid_job();

    let start = StartResources {
        os_adapter: MockCgroupOsAdapter::default(),
    };

    let result = start.start(&state, &job, 1234);

    assert!(matches!(
        result,
        Err(StartResourcesError::AllocationNotFound)
    ));
}

#[test]
fn start_fails_when_cgroup_creation_fails() {
    let (state, job) = create_state_with_allocation();

    let start = StartResources {
        os_adapter: MockCgroupOsAdapter {
            fail_create_dir: true,
            ..Default::default()
        },
    };

    let result = start.start(&state, &job, 1234);

    assert!(matches!(
        result,
        Err(StartResourcesError::CgroupCreationFailed(_))
    ));
}

#[test]
fn start_fails_when_memory_limit_write_fails() {
    let (state, job) = create_state_with_allocation();

    let start = StartResources {
        os_adapter: MockCgroupOsAdapter {
            fail_write_file: true,
            ..Default::default()
        },
    };

    let result = start.start(&state, &job, 1234);

    assert!(matches!(
        result,
        Err(StartResourcesError::MemoryLimitWriteFailed(_))
    ));
}
