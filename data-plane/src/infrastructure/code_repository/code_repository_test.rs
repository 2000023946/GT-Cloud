use crate::{
    infrastructure::{
        code_repository::code_repository::CodeRepository,
        file_system::mock_file_system::MockFileSystem,
    },
    ports::{
        i_code_repository::{CodeRepositoryError, ICodeRepository},
        i_file_system::{FileSystemError, IFileSystem},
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
fn create_fails_when_path_has_no_file_name() {
    let repository = CodeRepository::new(MockFileSystem::new());

    let result = repository.create(
        b"fn main() {}".to_vec(),
        "/mock/..".to_string(),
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
// File system that fails every write with a chosen error.
struct WriteErrorFileSystem {
    error: FileSystemError,
}

impl IFileSystem for WriteErrorFileSystem {
    fn read_file(&self, _path: &str) -> Result<Vec<u8>, FileSystemError> {
        Ok(Vec::new())
    }

    fn write_file(
        &self,
        _path: &str,
        _contents: &[u8],
    ) -> Result<(), FileSystemError> {
        Err(self.error.clone())
    }

    fn remove_file(&self, _path: &str) -> Result<(), FileSystemError> {
        Ok(())
    }

    fn create_directory(&self, _path: &str) -> Result<(), FileSystemError> {
        Ok(())
    }

    fn remove_directory(&self, _path: &str) -> Result<(), FileSystemError> {
        Ok(())
    }

    fn remove_directory_all(
        &self,
        _path: &str,
    ) -> Result<(), FileSystemError> {
        Ok(())
    }

    fn directory_exists(&self, _path: &str) -> bool {
        true
    }
}

#[test]
fn create_keeps_the_file_system_error_kind() {
    let errors = vec![
        FileSystemError::PermissionDenied,
        FileSystemError::DiskFull,
        FileSystemError::ParentDirectoryNotFound,
        FileSystemError::AlreadyExists,
    ];

    for error in errors {
        let expected = format!("{error:?}");
        let repository = CodeRepository::new(WriteErrorFileSystem { error });

        let result = repository.create(
            b"fn main() {}".to_vec(),
            "/mock/code.rs".to_string(),
            "job-123".to_string(),
        );

        match result {
            Err(CodeRepositoryError::FileCreationFailed(actual)) => {
                assert_eq!(format!("{actual:?}"), expected);
            }
            other => panic!(
                "expected FileCreationFailed({expected}), got {other:?}"
            ),
        }
    }
}
