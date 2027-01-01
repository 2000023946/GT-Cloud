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

#[test]
fn delete_records_deleted_path() {
    let repository = MockCodeRepository::new();
    let path = "/mock/code.rs".to_string();

    let result = repository.delete(path.clone());

    assert!(result.is_ok());
    assert_eq!(
        *repository.deleted_paths.borrow(),
        vec![path]
    );
}

#[test]
fn delete_records_path_even_when_deletion_fails() {
    let repository = MockCodeRepository {
        fail_delete: true,
        ..Default::default()
    };

    let path = "/mock/code.rs".to_string();

    let result = repository.delete(path.clone());

    assert!(result.is_err());
    assert_eq!(
        *repository.deleted_paths.borrow(),
        vec![path]
    );
}

#[test]
fn delete_all_succeeds() {
    let repository = MockCodeRepository::new();

    let result = repository.delete_all();

    assert!(result.is_ok());
    assert!(*repository.delete_all_called.borrow());
}

#[test]
fn delete_all_fails_when_configured() {
    let repository = MockCodeRepository {
        fail_delete_all: true,
        ..Default::default()
    };

    let result = repository.delete_all();

    assert!(matches!(
        result,
        Err(CodeRepositoryError::FileDeletionFailed(
            FileSystemError::Other(_)
        ))
    ));

    assert!(*repository.delete_all_called.borrow());
}