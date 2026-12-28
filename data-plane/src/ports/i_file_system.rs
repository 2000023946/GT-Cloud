use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FileSystemError {
    ParentDirectoryNotFound,
    PermissionDenied,
    FileNotFound,
    DirectoryNotFound,
    AlreadyExists,
    DirectoryNotEmpty,
    DiskFull,
    InvalidPath,
    IsDirectory,
    NotADirectory,
    Other(String),
}

pub trait IFileSystem {
    fn read_file(
        &self,
        path: &str,
    ) -> Result<Vec<u8>, FileSystemError>;

    fn write_file(
        &self,
        path: &str,
        contents: &[u8],
    ) -> Result<(), FileSystemError>;

    fn remove_file(
        &self,
        path: &str,
    ) -> Result<(), FileSystemError>;

    fn create_directory(
        &self,
        path: &str,
    ) -> Result<(), FileSystemError>;

    // Non-recursive directory removal (cgroups).
    fn remove_directory(
        &self,
        path: &str,
    ) -> Result<(), FileSystemError>;

    // Recursive directory removal (job working directories).
    fn remove_directory_all(
        &self,
        path: &str,
    ) -> Result<(), FileSystemError>;

    fn directory_exists(&self, path: &str) -> bool;
}