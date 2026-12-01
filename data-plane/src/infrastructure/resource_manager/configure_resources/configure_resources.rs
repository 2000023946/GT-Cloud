
use crate::{
    domain::job::Job,
    infrastructure::resource_manager::{
        helpers::resource_path_manager::ResourcePathManager,
        states::{
            resource_allocation::ResourceAllocation, resource_manager_state::ResourceManagerState,
        },
    },
};

pub struct ConfigureResources {
    pub(crate) resource_path_manager: ResourcePathManager,
}

impl ConfigureResources {
    /// Validates and records the resource allocation requested by a job.
    ///
    /// This prepares configuration state only. Applying limits to a process is
    /// deliberately deferred to the future cgroup/runtime integration.
    pub fn configure(&self, state: &mut ResourceManagerState, job: &Job) -> Result<(), String> {
        let job_id = &job.id;

        if let Err(message) = validate_job_id(job_id) {
            return Err(message.to_string());
        }

        if job.resources.cpu == 0.0 {
            return Err("CPU allocation must be greater than zero".to_string());
        }

        if job.resources.memory == 0.0 {
            return Err("Memory allocation must be greater than zero".to_string());
        }

        let allocation = ResourceAllocation {
            cpu: job.resources.cpu,
            memory: job.resources.memory,
            resource_path: self.resource_path_manager.get_path(job_id),
        };

        // Insert only after validation so a failed reconfiguration preserves
        // the job's last valid allocation.
        state.allocations.insert(job_id.to_string(), allocation);

        Ok(())
    }
}

fn validate_job_id(job_id: &str) -> Result<(), &'static str> {
    if job_id.trim().is_empty() {
        return Err("Job ID cannot be empty");
    }

    if !job_id
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err("Job ID may contain only letters, numbers, hyphens, and underscores");
    }

    Ok(())
}
