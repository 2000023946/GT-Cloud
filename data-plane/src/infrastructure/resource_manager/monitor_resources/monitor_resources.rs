use std::{collections::HashMap, time::Instant};

use crate::{
    domain::{job::Job, resource_states::resource_states::ResourceStates},
    infrastructure::resource_manager::{
        monitor_resources::monitor_resources_os_adapter::ResourceMonitorOsAdapter,
        states::resource_manager_state::ResourceManagerState,
    },
    ports::{logger::Logger, metrics::Metrics},
};

const SUCCESS_METRIC: &str = "resource.monitor.success";
const FAILURE_METRIC: &str = "resource.monitor.failure";
const DURATION_METRIC: &str = "resource.monitor.duration_ms";

pub struct MonitorResources<L, M, O>
where
    L: Logger,
    M: Metrics,
    O: ResourceMonitorOsAdapter,
{
    pub(crate) logger: L,
    pub(crate) metrics: M,
    pub(crate) os_adapter: O,
}

impl<L, M, O> MonitorResources<L, M, O>
where
    L: Logger,
    M: Metrics,
    O: ResourceMonitorOsAdapter,
{
    /// Reads live CPU and memory usage for a job and checks them against limits.
    ///
    /// Returns an error if the job has not been started (no PID recorded) or if
    /// OS reads fail.
    pub fn monitor(
        &self,
        state: &ResourceManagerState,
        job: &Job,
    ) -> Result<ResourceStates, String> {
        let started_at = Instant::now();
        let job_id = &job.id;

        let result = self.do_monitor(state, job_id);

        match &result {
            Ok(states) => {
                let mut fields = HashMap::new();
                fields.insert("job_id".to_string(), job_id.clone());
                fields.insert("cpu_usage".to_string(), states.cpu_usage.to_string());
                fields.insert("memory_usage".to_string(), states.memory_usage.to_string());
                fields.insert("within_limits".to_string(), states.within_limits.to_string());

                self.logger.info("Resources monitored for job", fields);
                self.metrics.increment(SUCCESS_METRIC, 1.0);
            }
            Err(message) => {
                let mut fields = HashMap::new();
                fields.insert("job_id".to_string(), job_id.clone());
                fields.insert("reason".to_string(), message.clone());

                self.logger.error("Failed to monitor resources", fields);
                self.metrics.increment(FAILURE_METRIC, 1.0);
            }
        }

        self.observe_duration(started_at);
        result
    }

    fn do_monitor(
        &self,
        state: &ResourceManagerState,
        job_id: &str,
    ) -> Result<ResourceStates, String> {
        let allocation = state
            .get_allocation(job_id)
            .ok_or_else(|| format!("No allocation found for job {} — configure must be called before monitor", job_id))?;

        let pid = allocation
            .pid
            .ok_or_else(|| format!("No PID recorded for job {} — start must be called before monitor", job_id))?;

        let memory_usage = self.os_adapter.read_memory_bytes(pid)?;
        let cpu_usage = self.os_adapter.read_cpu_usage(pid)?;

        // CPU limit is in cores; usage here is a [0,1] fraction of one core.
        // A job within its CPU core budget will have usage < allocated cores.
        let within_limits =
            memory_usage <= allocation.memory && cpu_usage <= allocation.cpu as f32;

        Ok(ResourceStates {
            cpu_usage,
            memory_usage,
            within_limits,
        })
    }

    fn observe_duration(&self, started_at: Instant) {
        self.metrics.observe(
            DURATION_METRIC,
            started_at.elapsed().as_secs_f64() * 1_000.0,
        );
    }
}
