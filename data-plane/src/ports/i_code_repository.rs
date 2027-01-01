use serde::{Deserialize, Serialize};

use crate::ports::i_file_system::FileSystemError;

#[derive(Debug, Serialize, Deserialize)]
pub enum CodeRepositoryError {
    FileCreationFailed(FileSystemError),
    FileDeletionFailed(FileSystemError),
}

pub trait ICodeRepository {
    fn create(
        &self,
        code: Vec<u8>,
        path: String,
        job_id: String,
    ) -> Result<(), CodeRepositoryError>;

    fn delete(
        &self,
        path: String,
    ) -> Result<(), CodeRepositoryError>;
    fn delete_all(
        &self
    ) -> Result<(), CodeRepositoryError>;
}