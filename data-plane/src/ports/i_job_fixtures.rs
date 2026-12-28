
use crate::domain::job::{Job, job::JobError};

pub trait IJobFixtures {
    fn valid_job(&self) -> Job;

    fn empty_id_job(&self) -> Result<Job, JobError>;

    fn empty_name_job(&self) -> Result<Job, JobError>;

    fn invalid_cpu_job(&self) -> Result<Job, JobError>;

    fn invalid_memory_job(&self) -> Result<Job, JobError>;
}
