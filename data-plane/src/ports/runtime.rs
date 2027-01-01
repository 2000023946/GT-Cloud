
use serde::{Deserialize, Serialize};

use crate::{
    domain::job::Job,
    infrastructure::runtime::{
        configure_runtime::configure_runtime::ConfigureRuntimeError,
        start_runtime::start_runtime::StartRuntimeError,
        stop_runtime::stop_runtime::StopRuntimeError,
    },
};

#[derive(Debug, Serialize, Deserialize)]
pub enum RuntimeError {
    Configure(ConfigureRuntimeError),
    Start(StartRuntimeError),
    Stop(StopRuntimeError),
}

pub trait Runtime {
    fn configure(&self, job: &Job) -> Result<(), RuntimeError>;
    fn get_pid(&self, job: &Job) -> Result<u32, String>;
    fn start(&self, job: &Job) -> Result<(), RuntimeError>;
    fn stop(&self, job_id: String) -> Result<(), RuntimeError>;
    fn cleanup(&self, job_id: String) -> Result<(), String>;
    fn get_jobs(&self) -> Result<Vec<String>, String>;
    fn delete_all_jobs(&self) -> Result<(), String>;
}
