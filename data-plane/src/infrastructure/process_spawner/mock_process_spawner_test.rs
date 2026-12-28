
use crate::{
    domain::child_process::child_process::ChildProcess, infrastructure::process_spawner::mock_process_spawner::MockProcessSpawner, ports::i_process_spawner::IProcessSpawner,
};

#[test]
fn create_stack_succeeds() {
    let spawner = MockProcessSpawner::new();

    assert!(spawner.create_stack().is_ok());
}

#[test]
fn create_stack_fails() {
    let mut spawner = MockProcessSpawner::new();
    spawner.fail_create_stack = true;

    assert!(spawner.create_stack().is_err());
}

#[test]
fn create_process_succeeds() {
    let spawner = MockProcessSpawner::new();
    let mut stack = vec![0u8; 1024];

    let result = spawner.create_process(
        &mut stack,
        ChildProcess {
            program: "test".to_string(),
            args: vec![],
            working_directory: None,
            environment: vec![],
        },
    );

    assert_eq!(result.unwrap(), 1234);
}

#[test]
fn create_process_fails() {
    let mut spawner = MockProcessSpawner::new();
    spawner.fail_create_process = true;

    let mut stack = vec![0u8; 1024];

    let result = spawner.create_process(
        &mut stack,
        ChildProcess {
            program: "test".to_string(),
            args: vec![],
            working_directory: None,
            environment: vec![],
        },
    );

    assert!(result.is_err());
}
