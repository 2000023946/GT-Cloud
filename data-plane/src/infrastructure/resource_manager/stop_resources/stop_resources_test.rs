
use crate::{
    domain::job::Job, infrastructure::{
        cgroups_os_adapter::mock_cgroups_os_adapter::MockCgroupOsAdapter, job_fixtures::job_fixtures::JobFixtures, resource_manager::{
            states::{
                resource_allocation::ResourceAllocation,
                resource_manager_state::ResourceManagerState,
            },
            stop_resources::stop_resources::{StopResources, StopResourcesError},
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
fn stop_succeeds_and_removes_allocation() {
    let (mut state, job) = create_state_with_allocation();

    let stop = StopResources {
        os_adapter: MockCgroupOsAdapter::default(),
    };

    let result = stop.stop(&mut state, job.id.clone());

    assert!(result.is_ok());
    assert!(!state.allocations.contains_key(&job.id));
}

#[test]
fn stop_fails_when_cgroup_removal_fails() {
    let (mut state, job) = create_state_with_allocation();

    let stop = StopResources {
        os_adapter: MockCgroupOsAdapter {
            fail_remove_dir: true,
            ..Default::default()
        },
    };

    let result = stop.stop(&mut state, job.id.clone());

    assert!(matches!(
        result,
        Err(StopResourcesError::CgroupRemovalFailed(_))
    ));

    // The allocation should remain because removal failed.
    assert!(state.allocations.contains_key(&job.id));
}

#[test]
fn stop_succeeds_when_allocation_does_not_exist() {
    let fixtures = JobFixtures;
    let mut state = create_state();
    let job = fixtures.valid_job();

    let stop = StopResources {
        os_adapter: MockCgroupOsAdapter::default(),
    };

    let result = stop.stop(&mut state, job.id.clone());

    assert!(result.is_ok());
    assert!(!state.allocations.contains_key(&job.id));
}
