use serde::{Deserialize, Serialize};

use crate::{
    domain::job::Job,
    infrastructure::resource_manager::{
        initialize_cgroups::initialize_cgroups::InitializeCgroupsError,
        start_resources::start_resources::StartResourcesError,
        stop_resources::stop_resources::StopResourcesError,
    },
};

#[derive(Debug, Serialize, Deserialize)]
pub enum ResourceManagerError {
    StateLockPoisoned(String),
    InitializeFailed(InitializeCgroupsError),
    StartFailed(StartResourcesError),
    StopFailed(StopResourcesError),
}

pub trait ResourceManager {
    fn configure(&self, job: &Job) -> Result<(), ResourceManagerError>;

    fn start(&self, job: &Job, pid: u32) -> Result<(), ResourceManagerError>;

    fn stop(&self, job_id: String) -> Result<(), ResourceManagerError>;
    fn delete_all_jobs(&self) -> Result<(), ResourceManagerError>;
}