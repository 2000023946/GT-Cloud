
use serde::{Deserialize, Serialize};

use crate::ports::i_file_system::FileSystemError;

#[derive(Debug, Serialize, Deserialize)]
pub enum WorkingDirectoryError {
    DirectoryCreationFailed(FileSystemError),
}

pub trait IWorkingDirectoryManager {
    fn get_directory(&self, job_id: &str) -> String;

    fn get_resource_root(&self) -> String;

    fn create_directory(
        &self,
        job_id: &str,
    ) -> Result<String, WorkingDirectoryError>;
}
