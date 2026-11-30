use std::collections::HashMap;
use std::sync::RwLock;

use crate::infrastructure::resource_manager::states::resource_allocation::ResourceAllocation;

/// In-memory registry of the resource allocations prepared on this worker.
///
/// Uses `RwLock` so multiple threads can read simultaneously (e.g. concurrent
/// monitor calls) while writes (configure, start, cleanup) are exclusive.
pub struct ResourceManagerState {
    allocations: RwLock<HashMap<String, ResourceAllocation>>,
}

impl ResourceManagerState {
    pub fn new() -> Self {
        Self {
            allocations: RwLock::new(HashMap::new()),
        }
    }

    /// Inserts or replaces the allocation for a job.
    pub fn insert_allocation(&self, job_id: String, allocation: ResourceAllocation) {
        self.allocations.write().unwrap().insert(job_id, allocation);
    }

    /// Returns a clone of the allocation for a job, or `None` if not found.
    pub fn get_allocation(&self, job_id: &str) -> Option<ResourceAllocation> {
        self.allocations.read().unwrap().get(job_id).cloned()
    }

    /// Removes the allocation for a job, returning it if it existed.
    pub fn remove_allocation(&self, job_id: &str) -> Option<ResourceAllocation> {
        self.allocations.write().unwrap().remove(job_id)
    }

    /// Sets the PID on an existing allocation.
    ///
    /// Returns an error if the job has not been configured yet.
    pub fn set_pid(&self, job_id: &str, pid: u32) -> Result<(), String> {
        let mut allocations = self.allocations.write().unwrap();
        match allocations.get_mut(job_id) {
            Some(allocation) => {
                allocation.pid = Some(pid);
                Ok(())
            }
            None => Err(format!(
                "No allocation found for job {} — configure must be called before start",
                job_id
            )),
        }
    }

    /// Returns the number of tracked allocations (used in tests).
    pub fn len(&self) -> usize {
        self.allocations.read().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.allocations.read().unwrap().is_empty()
    }
}

impl Default for ResourceManagerState {
    fn default() -> Self {
        Self::new()
    }
}
