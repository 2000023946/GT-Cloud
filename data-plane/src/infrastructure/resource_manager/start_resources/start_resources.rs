use crate::{
    domain::job::Job,
    infrastructure::resource_manager::states::resource_manager_state::ResourceManagerState,
};

pub struct StartResources;

impl StartResources {
    /// Associates a PID with a previously configured job.
    ///
    /// Returns an error if the job has not been configured yet.
    pub fn start(
        &self,
        state: &ResourceManagerState,
        job: &Job,
        pid: u32,
    ) -> Result<(), String> {
        let job_id = &job.id;

        if !state.allocations.contains_key(job_id.as_str()) {
            return Err(format!(
                "No allocation found for job {} — configure must be called before start",
                job_id
            ));
        }

        println!("Resources started for job {} with pid {}", job_id, pid);

        Ok(())
    }
}
