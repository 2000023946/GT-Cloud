use crate::domain::job::Job;


pub trait Runtime {
    fn configure(&self, job: &Job) -> Result<(), String>;

    fn get_pid(&self, job: &Job) -> Result<u32, String>;

    fn start(&self, job: &Job) -> Result<(), String>;


    fn stop(&self, job_id: String) -> Result<(), String>;

    fn cleanup(&self, job_id: String) -> Result<(), String>;
    fn get_jobs(&self) -> Result<Vec<String>, String>;
}