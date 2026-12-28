use crate::{domain::job::{Job, job::JobError}, ports::i_job_fixtures::IJobFixtures};



pub struct JobFixtures;

impl IJobFixtures for JobFixtures {
    fn valid_job(&self) -> Job {
        Job::new(
            "job-1".to_string(),
            "test-job".to_string(),
            2.0,
            512.0,
            "/tmp/code".to_string(),
            "python main.py".to_string(),
            vec![],
        )
        .expect("Valid job fixture")
    }

    fn empty_id_job(&self) -> Result<Job, JobError> {
        Job::new(
            "".to_string(),
            "test-job".to_string(),
            2.0,
            512.0,
            "/tmp/code".to_string(),
            "python main.py".to_string(),
            vec![],
        )
    }

    fn empty_name_job(&self) -> Result<Job, JobError> {
        Job::new(
            "job-1".to_string(),
            "".to_string(),
            2.0,
            512.0,
            "/tmp/code".to_string(),
            "python main.py".to_string(),
            vec![],
        )
    }

    fn invalid_cpu_job(&self) -> Result<Job, JobError> {
        Job::new(
            "job-1".to_string(),
            "test-job".to_string(),
            -1.0,
            512.0,
            "/tmp/code".to_string(),
            "python main.py".to_string(),
            vec![],
        )
    }

    fn invalid_memory_job(&self) -> Result<Job, JobError> {
        Job::new(
            "job-1".to_string(),
            "test-job".to_string(),
            2.0,
            -1.0,
            "/tmp/code".to_string(),
            "python main.py".to_string(),
            vec![],
        )
    }
}
