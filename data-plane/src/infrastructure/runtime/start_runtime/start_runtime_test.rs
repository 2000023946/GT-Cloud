
use crate::{
    infrastructure::{
        job_fixtures::job_fixtures::JobFixtures,
        process_spawner::mock_process_spawner::MockProcessSpawner,
        runtime::{
            start_runtime::start_runtime::{
                StartRuntime,
                StartRuntimeError,
            },
            states::{
                process_state::ProcessState,
                runtime_state::RuntimeState,
            },
        },
    },
    ports::i_job_fixtures::IJobFixtures,
};

fn setup() -> (RuntimeState, JobFixtures) {
    let state = RuntimeState::new();
    let fixtures = JobFixtures;

    (state, fixtures)
}

fn add_process_state(state: &RuntimeState, job_id: String) {
    state.add_process(
        job_id,
        ProcessState {
            program: "test-program".to_string(),
            args: vec![],
            working_directory: Some("/tmp".to_string()),
            environment: vec![],
            pid: None,
        },
    );
}

#[test]
fn start_succeeds() {
    let (state, fixtures) = setup();
    let job = fixtures.valid_job();

    add_process_state(&state, job.id.clone());

    let start_runtime = StartRuntime::new(MockProcessSpawner::new());

    let result = start_runtime.start(&state, &job);

    assert!(result.is_ok());

    let process = state.get_process(&job.id).unwrap();

    assert_eq!(process.pid, Some(1234));
}

#[test]
fn start_fails_when_process_state_not_found() {
    let (state, fixtures) = setup();
    let job = fixtures.valid_job();

    let start_runtime = StartRuntime::new(MockProcessSpawner::new());

    let result = start_runtime.start(&state, &job);

    assert!(matches!(
        result,
        Err(StartRuntimeError::ProcessStateNotFound)
    ));
}

#[test]
fn start_fails_when_stack_creation_fails() {
    let (state, fixtures) = setup();
    let job = fixtures.valid_job();

    add_process_state(&state, job.id.clone());

    let mut mock = MockProcessSpawner::new();
    mock.fail_create_stack = true;

    let start_runtime = StartRuntime::new(mock);

    let result = start_runtime.start(&state, &job);

    assert!(matches!(
        result,
        Err(StartRuntimeError::StackOperationFailed(_))
    ));
}

#[test]
fn start_fails_when_process_creation_fails() {
    let (state, fixtures) = setup();
    let job = fixtures.valid_job();

    add_process_state(&state, job.id.clone());

    let mut mock = MockProcessSpawner::new();
    mock.fail_create_process = true;

    let start_runtime = StartRuntime::new(mock);

    let result = start_runtime.start(&state, &job);

    assert!(matches!(
        result,
        Err(StartRuntimeError::ProcessCreationFailed(_))
    ));
}
