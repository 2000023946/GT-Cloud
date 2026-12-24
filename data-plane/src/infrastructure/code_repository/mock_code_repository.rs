use crate::ports::{
    i_code_repository::{CodeRepositoryError, ICodeRepository},
    i_file_system::FileSystemError,
};

#[derive(Default, Clone)]
pub struct MockCodeRepository {
    pub fail_create: bool,
    pub fail_delete: bool,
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

    fn delete(&self, _path: String) -> Result<(), CodeRepositoryError> {
        if self.fail_delete {
            return Err(CodeRepositoryError::FileDeletionFailed(
                FileSystemError::Other(
                    "Mock file deletion failure".to_string(),
                ),
            ));
        }

        Ok(())
    }
}