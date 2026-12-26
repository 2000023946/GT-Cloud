use crate::{
    infrastructure::code_repository::mock_code_repository::MockCodeRepository,
    ports::{
        i_code_repository::{CodeRepositoryError, ICodeRepository},
        i_file_system::FileSystemError,
    },
};

#[test]
fn create_succeeds() {
    let repository = MockCodeRepository::new();

    let result = repository.create(
        b"fn main() {}".to_vec(),
        "/mock/code.rs".to_string(),
        "job-123".to_string(),
    );

    assert!(result.is_ok());
}

#[test]
fn create_fails_when_configured() {
    let repository = MockCodeRepository {
        fail_create: true,
        ..Default::default()
    };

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
    let repository = MockCodeRepository::new();

    let result = repository.delete("/mock/code.rs".to_string());

    assert!(result.is_ok());
    assert_eq!(
        *repository.deleted_paths.borrow(),
        vec!["/mock/code.rs".to_string()]
    );
}

#[test]
fn delete_fails_when_configured() {
    let repository = MockCodeRepository {
        fail_delete: true,
        ..Default::default()
    };

    let result = repository.delete("/mock/code.rs".to_string());

    assert!(matches!(
        result,
        Err(CodeRepositoryError::FileDeletionFailed(
            FileSystemError::Other(_)
        ))
    ));
}