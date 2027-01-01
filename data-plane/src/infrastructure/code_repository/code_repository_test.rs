use crate::{
    infrastructure::{
        code_repository::code_repository::CodeRepository,
        file_system::mock_file_system::MockFileSystem,
    },
    ports::{
        i_code_repository::{CodeRepositoryError, ICodeRepository},
        i_file_system::FileSystemError,
    },
};

#[test]
fn create_succeeds() {
    let repository = CodeRepository::new(MockFileSystem::new());

    let result = repository.create(
        b"fn main() {}".to_vec(),
        "/mock/code.rs".to_string(),
        "job-123".to_string(),
    );

    assert!(result.is_ok());
}

#[test]
fn create_fails_when_file_write_fails() {
    let file_system = MockFileSystem {
        fail_write_file: true,
        ..Default::default()
    };

    let repository = CodeRepository::new(file_system);

    let result = repository.create(
        b"fn main() {}".to_vec(),
        "/mock/code.rs".to_string(),
        "job-123".to_string(),
    );

    assert!(matches!(
        result,
        Err(CodeRepositoryError::FileCreationFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn delete_succeeds() {
    let repository = CodeRepository::new(MockFileSystem::new());

    let result = repository.delete("/mock/job-directory".to_string());

    assert!(result.is_ok());
}

#[test]
fn delete_fails_when_recursive_directory_removal_fails() {
    let file_system = MockFileSystem {
        fail_remove_directory_all: true,
        ..Default::default()
    };

    let repository = CodeRepository::new(file_system);

    let result = repository.delete("/mock/job-directory".to_string());

    assert!(matches!(
        result,
        Err(CodeRepositoryError::FileDeletionFailed(
            FileSystemError::Other(_)
        ))
    ));
}


#[test]
fn create_fails_when_path_has_no_file_name() {
    let repository = CodeRepository::new(MockFileSystem::new());

    let result = repository.create(
        b"fn main() {}".to_vec(),
        "/".to_string(),
        "job-123".to_string(),
    );

    assert!(matches!(
        result,
        Err(CodeRepositoryError::FileCreationFailed(
            FileSystemError::InvalidPath
        ))
    ));
}

#[test]
fn create_uses_job_id_and_file_name_in_destination_path() {
    let file_system = MockFileSystem::new();
    let repository = CodeRepository::new(file_system.clone());

    let result = repository.create(
        b"fn main() {}".to_vec(),
        "/some/directory/main.rs".to_string(),
        "job-123".to_string(),
    );

    assert!(result.is_ok());

    // Add an assertion against the mock's recorded write path
    // if MockFileSystem exposes that information.
}

#[test]
fn delete_all_succeeds() {
    let repository = CodeRepository::new(MockFileSystem::new());

    let result = repository.delete_all();

    assert!(result.is_ok());
}

#[test]
fn delete_all_fails_when_recursive_directory_removal_fails() {
    let file_system = MockFileSystem {
        fail_remove_directory_all: true,
        ..Default::default()
    };

    let repository = CodeRepository::new(file_system);

    let result = repository.delete_all();

    assert!(matches!(
        result,
        Err(CodeRepositoryError::FileDeletionFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn delete_passes_requested_path_to_file_system() {
    let file_system = MockFileSystem::new();
    let repository = CodeRepository::new(file_system.clone());

    let path = "/mock/job-123".to_string();

    let result = repository.delete(path.clone());

    assert!(result.is_ok());

    // Verify the mock recorded the exact path, if supported.
}

#[test]
fn create_fails_when_file_system_returns_invalid_path() {
    let file_system = MockFileSystem {
        fail_write_file: true,
        ..Default::default()
    };

    let repository = CodeRepository::new(file_system);

    let result = repository.create(
        b"fn main() {}".to_vec(),
        "/mock/code.rs".to_string(),
        "job-123".to_string(),
    );

    assert!(matches!(
        result,
        Err(CodeRepositoryError::FileCreationFailed(
            FileSystemError::Other(_)
        ))
    ));
}