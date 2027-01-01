use std::cell::RefCell;

use crate::ports::{
    i_code_repository::{CodeRepositoryError, ICodeRepository},
    i_file_system::FileSystemError,
};

#[derive(Default, Clone)]
pub struct MockCodeRepository {
    pub fail_create: bool,
    pub fail_delete: bool,
    pub fail_delete_all: bool,
    pub deleted_paths: RefCell<Vec<String>>,
    pub delete_all_called: RefCell<bool>,
}

impl MockCodeRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ICodeRepository for MockCodeRepository {
    fn create(
        &self,
        _code: Vec<u8>,
        _path: String,
        _job_id: String,
    ) -> Result<(), CodeRepositoryError> {
        if self.fail_create {
            return Err(CodeRepositoryError::FileCreationFailed(
                FileSystemError::Other(
                    "Mock file creation failure".to_string(),
                ),
            ));
        }

        Ok(())
    }

    fn delete(&self, path: String) -> Result<(), CodeRepositoryError> {
        self.deleted_paths.borrow_mut().push(path);

        if self.fail_delete {
            return Err(CodeRepositoryError::FileDeletionFailed(
                FileSystemError::Other(
                    "Mock file deletion failure".to_string(),
                ),
            ));
        }

        Ok(())
    }

    fn delete_all(&self) -> Result<(), CodeRepositoryError> {
        *self.delete_all_called.borrow_mut() = true;

        if self.fail_delete_all {
            return Err(CodeRepositoryError::FileDeletionFailed(
                FileSystemError::Other(
                    "Mock delete all failure".to_string(),
                ),
            ));
        }

        Ok(())
    }
}