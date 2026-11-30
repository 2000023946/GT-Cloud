use std::{collections::HashMap, time::Instant};

use crate::{
    domain::job::Job,
    infrastructure::resource_manager::states::resource_manager_state::ResourceManagerState,
    ports::{logger::Logger, metrics::Metrics},
};

const SUCCESS_METRIC: &str = "resource.start.success";
const FAILURE_METRIC: &str = "resource.start.failure";
const DURATION_METRIC: &str = "resource.start.duration_ms";

pub struct StartResources<L, M>
where
    L: Logger,
    M: Metrics,
{
    pub(crate) logger: L,
    pub(crate) metrics: M,
}

impl<L, M> StartResources<L, M>
where
    L: Logger,
    M: Metrics,
{
    /// Associates a running PID with a previously configured job allocation.
    ///
    /// Must be called after `configure` and before `monitor`. Returns an error
    /// if no allocation exists for the job (i.e. `configure` was not called first).
    pub fn start(
        &self,
        state: &ResourceManagerState,
        job: &Job,
        pid: u32,
    ) -> Result<(), String> {
        let started_at = Instant::now();
        let job_id = &job.id;

        match state.set_pid(job_id, pid) {
            Ok(()) => {
                let mut fields = HashMap::new();
                fields.insert("job_id".to_string(), job_id.clone());
                fields.insert("pid".to_string(), pid.to_string());

                self.logger.info("Resources started for job", fields);
                self.metrics.increment(SUCCESS_METRIC, 1.0);
                self.observe_duration(started_at);

                Ok(())
            }
            Err(message) => {
                let mut fields = HashMap::new();
                fields.insert("job_id".to_string(), job_id.clone());
                fields.insert("reason".to_string(), message.clone());

                self.logger.error("Failed to start resources", fields);
                self.metrics.increment(FAILURE_METRIC, 1.0);
                self.observe_duration(started_at);

                Err(message)
            }
        }
    }

    fn observe_duration(&self, started_at: Instant) {
        self.metrics.observe(
            DURATION_METRIC,
            started_at.elapsed().as_secs_f64() * 1_000.0,
        );
    }
}
