
use serde::{Deserialize, Serialize};

use crate::{
    domain::{globals::globals::{CPU_PERIOD_US, GT_CLOUD_CGROUP}, job::Job}, infrastructure::resource_manager::states::resource_manager_state::ResourceManagerState, ports::i_cgroups_os_adapter::{CgroupOsAdapter, CgroupOsError},
};



#[derive(Debug, Serialize, Deserialize)]
pub enum StartResourcesError {
    AllocationNotFound,
    CgroupCreationFailed(CgroupOsError),
    MemoryLimitWriteFailed(CgroupOsError),
    CpuLimitWriteFailed(CgroupOsError),
    ProcessAssignmentFailed(CgroupOsError),
}

pub struct StartResources<O: CgroupOsAdapter> {
    pub(crate) os_adapter: O,
}

impl<O: CgroupOsAdapter> StartResources<O> {
    /// Enforces resource limits on a running process via cgroups.
    ///
    /// Assumes the process with `pid` is already running.
    /// Must be called after `configure`.
    pub fn start(
        &self,
        state: &ResourceManagerState,
        job: &Job,
        pid: u32,
    ) -> Result<(), StartResourcesError> {
        let job_id = &job.id;

        let allocation = state
            .allocations
            .get(job_id)
            .ok_or(StartResourcesError::AllocationNotFound)?;

        let cgroup_path = format!("{}/{}", GT_CLOUD_CGROUP, job_id);

        // 1. Create the cgroup directory
        self.os_adapter
            .create_dir(&cgroup_path)
            .map_err(StartResourcesError::CgroupCreationFailed)?;

        // 2. Set memory limit in bytes (memory is stored in MB)
        let memory_bytes = (allocation.memory * 1024.0 * 1024.0) as u64;

        self.os_adapter
            .write_file(
                &format!("{}/memory.max", cgroup_path),
                &memory_bytes.to_string(),
            )
            .map_err(StartResourcesError::MemoryLimitWriteFailed)?;

        // 3. Set CPU limit: quota (us) and period (us)
        // cpu cores × period = quota
        let cpu_quota = (allocation.cpu * CPU_PERIOD_US as f32) as u32;

        self.os_adapter
            .write_file(
                &format!("{}/cpu.max", cgroup_path),
                &format!("{} {}", cpu_quota, CPU_PERIOD_US),
            )
            .map_err(StartResourcesError::CpuLimitWriteFailed)?;

        // 4. Add PID to cgroup
        self.os_adapter
            .write_file(
                &format!("{}/cgroup.procs", cgroup_path),
                &pid.to_string(),
            )
            .map_err(StartResourcesError::ProcessAssignmentFailed)?;

        Ok(())
    }
}