use serde::Deserialize;
use serde::Serialize;

use crate::domain::globals::globals::MAX_CPU;
use crate::domain::globals::globals::MAX_MEMORY;

#[derive(Clone, Debug)]
pub struct Resource {
    pub cpu: f32,
    pub memory: f32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]

pub enum ResourceError {
    CpuTooSmall,
    CpuTooLarge,
    MemoryTooSmall,
    MemoryTooLarge,
}

impl Resource {
    pub fn new(
        cpu: f32,
        memory: f32,
    ) -> Result<Self, ResourceError> {
        if cpu <= 0.0 {
            return Err(ResourceError::CpuTooSmall);
        }

        if cpu >= MAX_CPU as f32 {
            return Err(ResourceError::CpuTooLarge);
        }

        if memory <= 0.0 {
            return Err(ResourceError::MemoryTooSmall);
        }

        if memory >= MAX_MEMORY as f32 {
            return Err(ResourceError::MemoryTooLarge);
        }

        Ok(Self { cpu, memory })
    }
}