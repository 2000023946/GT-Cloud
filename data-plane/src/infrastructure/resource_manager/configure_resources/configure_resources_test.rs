
use crate::{infrastructure::{
        job_fixtures::job_fixtures::JobFixtures, resource_manager::{
            configure_resources::configure_resources::ConfigureResources,
            states::resource_manager_state::ResourceManagerState,
        }, resource_path_manager::resource_path_manager::ResourcePathManager,
    }, ports::i_job_fixtures::IJobFixtures};

fn create_configure_resources() -> ConfigureResources<ResourcePathManager> {
    ConfigureResources {
        resource_path_manager: ResourcePathManager::new(),
    }
}

#[test]
fn configure_records_job_allocation() {
    let fixtures = JobFixtures;
    let configure = create_configure_resources();
    let mut state = ResourceManagerState::default();
    let job = fixtures.valid_job();

    configure.configure(&mut state, &job);

    let allocation = state.allocations.get(&job.id)
        .expect("Allocation should exist");

    assert_eq!(allocation.cpu, job.resources.cpu);
    assert_eq!(allocation.memory, job.resources.memory);
    assert_eq!(
        allocation.resource_path,
        format!("/sys/fs/cgroup/gt-cloud/{}", job.id)
    );
}

#[test]
fn configure_updates_existing_allocation() {
    let fixtures = JobFixtures;
    let configure = create_configure_resources();
    let mut state = ResourceManagerState::default();
    let job = fixtures.valid_job();

    configure.configure(&mut state, &job);
    configure.configure(&mut state, &job);

    assert_eq!(state.allocations.len(), 1);
    assert!(state.allocations.contains_key(&job.id));
}
