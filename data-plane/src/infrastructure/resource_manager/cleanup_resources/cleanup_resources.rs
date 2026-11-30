use std::{collections::HashMap, time::Instant};

use crate::{
    domain::job::Job,
    infrastructure::resource_manager::states::resource_manager_state::ResourceManagerState,
    ports::{logger::Logger, metrics::Metrics},
};

const SUCCESS_METRIC: &str = "resource.cleanup.success";
const DURATION_METRIC: &str = "resource.cleanup.duration_ms";

pub struct CleanupResources<L, M>
where
    L: Logger,
    M: Metrics,
{
    pub(crate) logger: L,
    pub(crate) metrics: M,
}

impl<L, M> CleanupResources<L, M>
where
    L: Logger,
    M: Metrics,
{
    /// Removes the allocation for a job from state.
    ///
    /// Lenient: succeeds even if no allocation exists (cleanup is idempotent).
    pub fn cleanup(&self, state: &ResourceManagerState, job: &Job) -> Result<(), String> {
        let started_at = Instant::now();
        let job_id = &job.id;

        state.remove_allocation(job_id);

        let mut fields = HashMap::new();
        fields.insert("job_id".to_string(), job_id.clone());

        self.logger.info("Resources cleaned up for job", fields);
        self.metrics.increment(SUCCESS_METRIC, 1.0);
        self.observe_duration(started_at);

        Ok(())
    }

    fn observe_duration(&self, started_at: Instant) {
        self.metrics.observe(
            DURATION_METRIC,
            started_at.elapsed().as_secs_f64() * 1_000.0,
        );
    }
}
