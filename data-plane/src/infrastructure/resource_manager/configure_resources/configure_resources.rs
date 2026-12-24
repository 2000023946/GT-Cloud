
use crate::{
    domain::job::Job,
    infrastructure::resource_manager::states::{
        resource_allocation::ResourceAllocation,
        resource_manager_state::ResourceManagerState,
    },
    ports::i_resource_path_manager::IResourcePathManager,
};

pub struct ConfigureResources<P: IResourcePathManager> {
    pub(crate) resource_path_manager: P,
}

impl<P: IResourcePathManager> ConfigureResources<P> {
    /// Records the resource allocation requested by a job.
    ///
    /// This prepares configuration state only. Applying limits to a process
    /// is deliberately deferred to the cgroup/runtime integration.
    pub fn configure(
        &self,
        state: &mut ResourceManagerState,
        job: &Job,
    ) {
        let job_id = &job.id;

        let allocation = ResourceAllocation {
            cpu: job.resources.cpu,
            memory: job.resources.memory,
            resource_path: self.resource_path_manager.get_path(job_id),
        };

        // Insert the allocation after constructing it.
        state.allocations.insert(job_id.to_string(), allocation);
    }
}
