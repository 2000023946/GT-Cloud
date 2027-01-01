
use serde::Deserialize;

use crate::ports::i_file_system::FileSystemError;

#[derive(Debug, Clone, serde::Serialize, Deserialize)]
pub enum CgroupOsError {
    DirectoryCreationFailed(FileSystemError),
    FileReadFailed(FileSystemError),
    FileWriteFailed(FileSystemError),
    DirectoryRemovalFailed(FileSystemError),
}

pub trait CgroupOsAdapter {
    fn create_dir(&self, path: &str) -> Result<(), CgroupOsError>;

    fn read_file(&self, path: &str) -> Result<String, CgroupOsError>;

    fn write_file(
        &self,
        path: &str,
        content: &str,
    ) -> Result<(), CgroupOsError>;

    fn remove_dir(&self, path: &str) -> Result<(), CgroupOsError>;
    fn remove_all_cgroups(&self) -> Result<(), CgroupOsError>;
}
