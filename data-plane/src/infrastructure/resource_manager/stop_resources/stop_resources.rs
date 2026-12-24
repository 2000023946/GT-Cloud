
use serde::{Deserialize, Serialize};

use crate::{domain::globals::globals::GT_CLOUD_CGROUP, infrastructure::resource_manager::states::resource_manager_state::ResourceManagerState, ports::i_cgroups_os_adapter::{CgroupOsAdapter, CgroupOsError}};



#[derive(Debug, Serialize, Deserialize)]
pub enum StopResourcesError {
    CgroupRemovalFailed(CgroupOsError),
}

pub struct StopResources<O: CgroupOsAdapter> {
    pub(crate) os_adapter: O,
}

impl<O: CgroupOsAdapter> StopResources<O> {
    pub fn stop(
        &self,
        state: &mut ResourceManagerState,
        job_id: String,
    ) -> Result<(), StopResourcesError> {
        let cgroup_path = format!("{}/{}", GT_CLOUD_CGROUP, job_id);

        // Best-effort: remove the cgroup directory.
        self.os_adapter
            .remove_dir(&cgroup_path)
            .map_err(StopResourcesError::CgroupRemovalFailed)?;

        state.allocations.remove(&job_id);

        Ok(())
    }
}
