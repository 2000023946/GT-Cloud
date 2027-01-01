
use crate::{
    ports::{
        i_cgroups_os_adapter::{CgroupOsAdapter, CgroupOsError},
        i_file_system::FileSystemError,
    },
    infrastructure::cgroups_os_adapter::mock_cgroups_os_adapter::MockCgroupOsAdapter,
};

#[test]
fn create_dir_succeeds() {
    let adapter = MockCgroupOsAdapter::new();

    let result = adapter.create_dir("/mock/cgroup");

    assert!(result.is_ok());
}

#[test]
fn create_dir_fails() {
    let adapter = MockCgroupOsAdapter {
        fail_create_dir: true,
        ..Default::default()
    };

    let result = adapter.create_dir("/mock/cgroup");

    assert!(matches!(
        result,
        Err(CgroupOsError::DirectoryCreationFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn read_file_succeeds() {
    let adapter = MockCgroupOsAdapter::new();

    let result = adapter.read_file("/mock/cgroup/cgroup.procs");

    assert_eq!(result.unwrap(), "");
}

#[test]
fn read_file_fails() {
    let adapter = MockCgroupOsAdapter {
        fail_read_file: true,
        ..Default::default()
    };

    let result = adapter.read_file("/mock/cgroup/cgroup.procs");

    assert!(matches!(
        result,
        Err(CgroupOsError::FileReadFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn write_file_succeeds() {
    let adapter = MockCgroupOsAdapter::new();

    let result = adapter.write_file("/mock/cgroup/memory.max", "536870912");

    assert!(result.is_ok());
}

#[test]
fn write_file_fails() {
    let adapter = MockCgroupOsAdapter {
        fail_write_file: true,
        ..Default::default()
    };

    let result = adapter.write_file("/mock/cgroup/memory.max", "536870912");

    assert!(matches!(
        result,
        Err(CgroupOsError::FileWriteFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn remove_dir_succeeds() {
    let adapter = MockCgroupOsAdapter::new();

    let result = adapter.remove_dir("/mock/cgroup");

    assert!(result.is_ok());
}

#[test]
fn remove_dir_fails() {
    let adapter = MockCgroupOsAdapter {
        fail_remove_dir: true,
        ..Default::default()
    };

    let result = adapter.remove_dir("/mock/cgroup");

    assert!(matches!(
        result,
        Err(CgroupOsError::DirectoryRemovalFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn remove_all_cgroups_succeeds() {
    let adapter = MockCgroupOsAdapter::new();

    let result = adapter.remove_all_cgroups();

    assert!(result.is_ok());
}

#[test]
fn remove_all_cgroups_fails() {
    let adapter = MockCgroupOsAdapter {
        fail_remove_all_cgroups: true,
        ..Default::default()
    };

    let result = adapter.remove_all_cgroups();

    assert!(matches!(
        result,
        Err(CgroupOsError::DirectoryRemovalFailed(
            FileSystemError::Other(_)
        ))
    ));
}