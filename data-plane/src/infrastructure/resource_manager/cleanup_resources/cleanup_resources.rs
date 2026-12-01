use crate::infrastructure::resource_manager::states::resource_manager_state::ResourceManagerState;

pub struct CleanupResources;

impl CleanupResources {
    /// Removes the allocation for a job from state.
    ///
    /// Lenient: succeeds even if no allocation exists (cleanup is idempotent).
    pub fn cleanup(&self, state: &mut ResourceManagerState, job_id: String) -> Result<(), String> {
        state.allocations.remove(&job_id);
        Ok(())
    }
}
