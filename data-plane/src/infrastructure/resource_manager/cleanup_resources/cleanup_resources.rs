use crate::infrastructure::resource_manager::{
    start_resources::cgroup_os_adapter::CgroupOsAdapter,
    states::resource_manager_state::ResourceManagerState,
};

const CGROUP_ROOT: &str = "/sys/fs/cgroup/gt-cloud";

pub struct CleanupResources<O: CgroupOsAdapter> {
    pub(crate) os_adapter: O,
}

impl<O: CgroupOsAdapter> CleanupResources<O> {
    pub fn cleanup(&self, state: &mut ResourceManagerState, job_id: String) -> Result<(), String> {
        let cgroup_path = format!("{}/{}", CGROUP_ROOT, job_id);
        self.os_adapter.remove_dir(&cgroup_path)?;
        state.allocations.remove(&job_id);
        Ok(())
    }
}
