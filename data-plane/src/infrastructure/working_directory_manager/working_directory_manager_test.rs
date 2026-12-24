use crate::{
    infrastructure::{
        file_system::mock_file_system::MockFileSystem,
        working_directory_manager::working_directory_manager::WorkingDirectoryManager,
    },
    ports::{
        i_file_system::FileSystemError,
        i_working_directory_manager::{
            IWorkingDirectoryManager,
            WorkingDirectoryError,
        },
    },
};

#[test]
fn get_directory_returns_expected_path() {
    let manager = WorkingDirectoryManager::new(MockFileSystem::new());

    let result = manager.get_directory("job-123");

    assert_eq!(result, "/app/GT-Cloud/job-123");
}

#[test]
fn get_resource_root_returns_expected_path() {
    let manager = WorkingDirectoryManager::new(MockFileSystem::new());

    let result = manager.get_resource_root();

    assert_eq!(result, "/app/GT-Cloud/resource");
}

#[test]
fn create_directory_succeeds() {
    let manager = WorkingDirectoryManager::new(MockFileSystem::new());

    let result = manager.create_directory("job-123");

    assert_eq!(
        result.unwrap(),
        "/app/GT-Cloud/job-123"
    );
}

#[test]
fn create_directory_fails_when_filesystem_fails() {
    let file_system = MockFileSystem {
        fail_create_directory: true,
        ..Default::default()
    };

    let manager = WorkingDirectoryManager::new(file_system);

    let result = manager.create_directory("job-123");

    assert!(matches!(
        result,
        Err(WorkingDirectoryError::DirectoryCreationFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn with_root_uses_custom_root() {
    let manager = WorkingDirectoryManager::with_root(
        "/custom/working".to_string(),
        MockFileSystem::new(),
    );

    assert_eq!(
        manager.get_directory("job-123"),
        "/custom/working/job-123"
    );

    assert_eq!(
        manager.get_resource_root(),
        "/custom/working/resource"
    );
}

#[test]
fn get_directory_handles_trailing_slash() {
    let manager = WorkingDirectoryManager::with_root(
        "/custom/working///".to_string(),
        MockFileSystem::new(),
    );

    assert_eq!(
        manager.get_directory("job-123"),
        "/custom/working/job-123"
    );
}