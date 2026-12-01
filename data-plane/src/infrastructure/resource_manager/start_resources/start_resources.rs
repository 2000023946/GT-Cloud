use crate::{
    domain::job::Job,
    infrastructure::resource_manager::{
        start_resources::cgroup_os_adapter::CgroupOsAdapter,
        states::resource_manager_state::ResourceManagerState,
    },
};

const CGROUP_ROOT: &str = "/sys/fs/cgroup/gt-cloud";
// cgroup v2 CPU period in microseconds
const CPU_PERIOD_US: u32 = 100_000;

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
    ) -> Result<(), String> {
        let job_id = &job.id;

        let allocation = state
            .allocations
            .get(job_id)
            .ok_or_else(|| format!(
                "No allocation found for job {} — configure must be called before start",
                job_id
            ))?;

        let cgroup_path = format!("{}/{}", CGROUP_ROOT, job_id);

        // 1. Create the cgroup directory
        self.os_adapter.create_dir(&cgroup_path)?;

        // 2. Set memory limit in bytes (memory is stored in MB)
        let memory_bytes = (allocation.memory * 1024.0 * 1024.0) as u64;
        self.os_adapter.write_file(
            &format!("{}/memory.max", cgroup_path),
            &memory_bytes.to_string(),
        )?;

        // 3. Set CPU limit: quota (us) and period (us)
        //    cpu cores × period = quota  e.g. 2 cores × 100000 = 200000
        let cpu_quota = (allocation.cpu * CPU_PERIOD_US as f32) as u32;
        self.os_adapter.write_file(
            &format!("{}/cpu.max", cgroup_path),
            &format!("{} {}", cpu_quota, CPU_PERIOD_US),
        )?;

        // 4. Add PID to cgroup — kernel enforces limits from this point
        self.os_adapter.write_file(
            &format!("{}/cgroup.procs", cgroup_path),
            &pid.to_string(),
        )?;

        Ok(())
    }
}
