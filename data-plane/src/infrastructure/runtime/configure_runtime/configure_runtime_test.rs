
use crate::{
    infrastructure::{
        job_fixtures::job_fixtures::JobFixtures, runtime::{configure_runtime::configure_runtime::{
                ConfigureRuntime,
                ConfigureRuntimeError,
            }, states::runtime_state::RuntimeState}, working_directory_manager::mock_working_directory_manager::MockWorkingDirectoryManager,
    }, ports::{
        i_job_fixtures::IJobFixtures, i_working_directory_manager::WorkingDirectoryError,
    },
};

#[test]
fn configure_succeeds() {
    let fixtures = JobFixtures;
    let job = fixtures.valid_job();

    let manager = MockWorkingDirectoryManager::new();
    let configure = ConfigureRuntime::new(manager);
    let state = RuntimeState::new();

    let result = configure.configure(&state, &job);

    assert!(result.is_ok());
}

#[test]
fn configure_sets_process_program_and_arguments() {
    let fixtures = JobFixtures;
    let mut job = fixtures.valid_job();
    job.app.command = "python app.py --port 8080".to_string();

    let configure =
        ConfigureRuntime::new(MockWorkingDirectoryManager::new());

    let state = RuntimeState::new();

    configure.configure(&state, &job).unwrap();

    let process = state.get_process(&job.id).unwrap();

    assert_eq!(process.program, "python");
    assert_eq!(
        process.args,
        vec!["app.py", "--port", "8080"]
    );
}

#[test]
fn configure_sets_working_directory() {
    let fixtures = JobFixtures;
    let job = fixtures.valid_job();

    let configure =
        ConfigureRuntime::new(MockWorkingDirectoryManager::new());

    let state = RuntimeState::new();

    configure.configure(&state, &job).unwrap();

    let process = state.get_process(&job.id).unwrap();

    assert_eq!(
        process.working_directory,
        Some(format!("/mock/working_directory/{}", job.id))
    );
}

#[test]
fn configure_sets_environment() {
    let fixtures = JobFixtures;
    let job = fixtures.valid_job();

    let expected_environment = job.app.environment.clone();

    let configure =
        ConfigureRuntime::new(MockWorkingDirectoryManager::new());

    let state = RuntimeState::new();

    configure.configure(&state, &job).unwrap();

    let process = state.get_process(&job.id).unwrap();

    assert_eq!(process.environment, expected_environment);
}

#[test]
fn configure_fails_when_working_directory_creation_fails() {
    let fixtures = JobFixtures;
    let job = fixtures.valid_job();

    let manager = MockWorkingDirectoryManager {
        fail_create_directory: true,
        ..Default::default()
    };

    let configure = ConfigureRuntime::new(manager);
    let state = RuntimeState::new();

    let result = configure.configure(&state, &job);

    assert!(matches!(
        result,
        Err(ConfigureRuntimeError::WorkingDirectoryCreationFailed(
            WorkingDirectoryError::DirectoryCreationFailed(_)
        ))
    ));
}

#[test]
fn configure_accepts_empty_command_without_validation() {
    let fixtures = JobFixtures;
    let mut job = fixtures.valid_job();
    job.app.command = String::new();

    let configure =
        ConfigureRuntime::new(MockWorkingDirectoryManager::new());

    let state = RuntimeState::new();

    let result = configure.configure(&state, &job);

    assert!(result.is_ok());

    let process = state.get_process(&job.id).unwrap();

    assert_eq!(process.program, "");
    assert!(process.args.is_empty());
}
