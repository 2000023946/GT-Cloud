use serde::{Deserialize, Serialize};

use crate::{domain::globals::globals::{CGROUP_ROOT, GT_CLOUD_CGROUP, INIT_CGROUP}, ports::i_cgroups_os_adapter::{CgroupOsAdapter, CgroupOsError}};




#[derive(Debug, Serialize, Deserialize)]
pub enum InitializeCgroupsError {
    InitCgroupCreationFailed(CgroupOsError),
    ProcessListReadFailed(CgroupOsError),
    ProcessMigrationFailed(CgroupOsError),
    ParentControllerEnablementFailed(CgroupOsError),
    GtCloudCgroupCreationFailed(CgroupOsError),
    GtCloudControllerEnablementFailed(CgroupOsError),
}

pub struct InitializeCgroups<O: CgroupOsAdapter> {
    pub(crate) os_adapter: O,
}

impl<O: CgroupOsAdapter> InitializeCgroups<O> {
    pub fn initialize(&self) -> Result<(), InitializeCgroupsError> {
        // 1. Create the init cgroup.
        self.os_adapter
            .create_dir(INIT_CGROUP)
            .map_err(InitializeCgroupsError::InitCgroupCreationFailed)?;

        // 2. Move existing processes into init.
        for _ in 0..5 {
            let processes = self.os_adapter
                .read_file(&format!("{}/cgroup.procs", CGROUP_ROOT))
                .map_err(InitializeCgroupsError::ProcessListReadFailed)?;

            if processes.trim().is_empty() {
                break;
            }

            for pid in processes.lines() {
                self.os_adapter
                    .write_file(
                        &format!("{}/cgroup.procs", INIT_CGROUP),
                        pid.trim(),
                    )
                    .map_err(InitializeCgroupsError::ProcessMigrationFailed)?;
            }
        }

        // 3. Enable CPU and memory controllers on the parent.
        self.os_adapter
            .write_file(
                &format!("{}/cgroup.subtree_control", CGROUP_ROOT),
                "+cpu +memory",
            )
            .map_err(InitializeCgroupsError::ParentControllerEnablementFailed)?;

        // 4. Create the GT-Cloud cgroup.
        self.os_adapter
            .create_dir(GT_CLOUD_CGROUP)
            .map_err(InitializeCgroupsError::GtCloudCgroupCreationFailed)?;

        // 5. Enable controllers inside GT-Cloud.
        self.os_adapter
            .write_file(
                &format!("{}/cgroup.subtree_control", GT_CLOUD_CGROUP),
                "+cpu +memory",
            )
            .map_err(InitializeCgroupsError::GtCloudControllerEnablementFailed)?;

        Ok(())
    }
}
