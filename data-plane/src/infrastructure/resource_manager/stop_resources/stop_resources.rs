use crate::infrastructure::resource_manager::{
    start_resources::cgroup_os_adapter::CgroupOsAdapter,
    states::resource_manager_state::ResourceManagerState,
};

const CGROUP_ROOT: &str = "/sys/fs/cgroup/gt-cloud";

pub struct StopResources<O: CgroupOsAdapter> {
    pub(crate) os_adapter: O,
}

impl<O: CgroupOsAdapter> StopResources<O> {
    pub fn stop(&self, state: &mut ResourceManagerState, job_id: String) -> Result<(), String> {
        let cgroup_path = format!("{}/{}", CGROUP_ROOT, job_id);
        // Best-effort: remove the cgroup dir; processes already exited by this point.
        self.os_adapter.remove_dir(&cgroup_path)?;
        state.allocations.remove(&job_id);
        Ok(())
    }
}
