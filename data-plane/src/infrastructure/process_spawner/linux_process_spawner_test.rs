
#[cfg(target_os = "linux")]
use crate::{
    infrastructure::process_spawner::linux_process_spawner::LinuxProcessSpawner,
    ports::i_process_spawner::IProcessSpawner,
};

#[cfg(target_os = "linux")]
#[test]
fn create_stack_succeeds() {
    let spawner = LinuxProcessSpawner::new();

    let result = spawner.create_stack();

    assert!(result.is_ok());
    assert!(!result.unwrap().is_empty());
}
