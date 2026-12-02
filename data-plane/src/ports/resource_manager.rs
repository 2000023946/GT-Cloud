use crate::domain::job::Job;

pub trait ResourceManager {
    fn configure(&self, job: &Job) -> Result<(), String>;

    fn start(&self, job: &Job, pid: u32) -> Result<(), String>;

    fn stop(&self, job_id: String) -> Result<(), String>;

    fn cleanup(&self, job_id: String) -> Result<(), String>;
}
