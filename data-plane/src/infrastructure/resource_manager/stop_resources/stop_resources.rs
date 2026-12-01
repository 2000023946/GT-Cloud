use crate::infrastructure::resource_manager::states::resource_manager_state::ResourceManagerState;

pub struct StopResources;

impl StopResources {
    /// Stops tracking resources for a job.
    ///
    /// Lenient: succeeds even if no allocation exists.
    pub fn stop(&self, state: &mut ResourceManagerState, job_id: String) -> Result<(), String> {
        state.allocations.remove(&job_id);
        Ok(())
    }
}
