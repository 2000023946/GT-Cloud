
use std::{fs, io};

use crate::ports::i_file_system::{FileSystemError, IFileSystem};
#[derive(Clone)]
pub struct RealFileSystem;

impl RealFileSystem {
    pub fn new() -> Self {
        Self
    }

    fn map_error(error: io::Error) -> FileSystemError {
        match error.kind() {
            io::ErrorKind::NotFound => FileSystemError::FileNotFound,
            io::ErrorKind::PermissionDenied => FileSystemError::PermissionDenied,
            io::ErrorKind::AlreadyExists => FileSystemError::AlreadyExists,
            io::ErrorKind::InvalidInput => FileSystemError::InvalidPath,
            io::ErrorKind::StorageFull => FileSystemError::DiskFull,
            io::ErrorKind::DirectoryNotEmpty => FileSystemError::DirectoryNotEmpty,
            _ => {
                #[cfg(target_os = "macos")]
                if error.raw_os_error() == Some(66) {
                    return FileSystemError::DirectoryNotEmpty;
                }

                #[cfg(target_os = "linux")]
                if error.raw_os_error() == Some(39) {
                    return FileSystemError::DirectoryNotEmpty;
                }

                FileSystemError::Other(error.to_string())
            }
        }
    }

}

impl IFileSystem for RealFileSystem {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, FileSystemError> {
        fs::read(path).map_err(Self::map_error)
    }

    fn write_file(
        &self,
        path: &str,
        contents: &[u8],
    ) -> Result<(), FileSystemError> {
        let parent = std::path::Path::new(path)
            .parent()
            .ok_or(FileSystemError::InvalidPath)?;

        fs::create_dir_all(parent).map_err(Self::map_error)?;

        fs::write(path, contents).map_err(Self::map_error)
    }

    fn remove_file(&self, path: &str) -> Result<(), FileSystemError> {
        fs::remove_file(path).map_err(Self::map_error)
    }

    fn create_directory(&self, path: &str) -> Result<(), FileSystemError> {
        fs::create_dir_all(path).map_err(Self::map_error)
    }

    fn remove_directory(&self, path: &str) -> Result<(), FileSystemError> {
        fs::remove_dir(path).map_err(Self::map_error)
    }

    fn remove_directory_all(&self, path: &str) -> Result<(), FileSystemError> {
        fs::remove_dir_all(path).map_err(Self::map_error)
    }

    fn directory_exists(&self, path: &str) -> bool {
        std::path::Path::new(path).is_dir()
    }
}
