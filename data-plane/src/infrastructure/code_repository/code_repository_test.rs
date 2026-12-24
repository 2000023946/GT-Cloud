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