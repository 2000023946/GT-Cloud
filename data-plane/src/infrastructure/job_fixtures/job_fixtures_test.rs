use crate::{
    domain::{
        job::job::JobError,
        resource::resource::ResourceError,
    },
    infrastructure::job_fixtures::job_fixtures::JobFixtures,
    ports::i_job_fixtures::IJobFixtures,
};

#[test]
fn valid_job_returns_valid_job() {
    let fixtures = JobFixtures;

    let result = fixtures.valid_job();

    assert_eq!(result.id, "job-1");
    assert_eq!(result.name, "test-job");
    assert_eq!(result.resources.cpu, 2.0);
    assert_eq!(result.resources.memory, 512.0);
}

#[test]
fn empty_id_job_returns_error() {
    let fixtures = JobFixtures;

    let result = fixtures.empty_id_job();

    assert!(matches!(result, Err(JobError::EmptyId)));
}

#[test]
fn empty_name_job_returns_error() {
    let fixtures = JobFixtures;

    let result = fixtures.empty_name_job();

    assert!(matches!(result, Err(JobError::EmptyName)));
}

#[test]
fn invalid_cpu_job_returns_error() {
    let fixtures = JobFixtures;

    let result = fixtures.invalid_cpu_job();

    assert!(matches!(
        result,
        Err(JobError::ResourceError(ResourceError::CpuTooSmall))
    ));
}

#[test]
fn invalid_memory_job_returns_error() {
    let fixtures = JobFixtures;

    let result = fixtures.invalid_memory_job();

    assert!(matches!(
        result,
        Err(JobError::ResourceError(ResourceError::MemoryTooSmall))
    ));
}