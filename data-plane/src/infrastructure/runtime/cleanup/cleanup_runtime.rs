
use crate::{
    domain::job::Job,
    infrastructure::runtime::states::runtime_state::RuntimeState,
};

pub struct CleanupRuntime;

impl CleanupRuntime {
    pub fn new() -> Self {
        Self
    }

    pub fn cleanup(
        &self,
        state: &RuntimeState,
        job_id: String,
    ) -> Result<(), String> {
        state.remove_process(&job_id);
        state.remove_stack(&job_id);

        Ok(())
    }
}
