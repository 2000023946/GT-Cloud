use crate::ports::i_file_system::{FileSystemError, IFileSystem};

#[derive(Default, Clone)]
pub struct MockFileSystem {
    pub fail_read_file: bool,
    pub fail_write_file: bool,
    pub fail_remove_file: bool,
    pub fail_create_directory: bool,
    pub fail_remove_directory: bool,
    pub fail_remove_directory_all: bool,
    pub directory_exists: bool,
    pub read_contents: Vec<u8>,
}

impl MockFileSystem {
    pub fn new() -> Self {
        Self::default()
    }

    fn error() -> FileSystemError {
        FileSystemError::Other("Mock filesystem failure".to_string())
    }
}

impl IFileSystem for MockFileSystem {
    fn read_file(&self, _path: &str) -> Result<Vec<u8>, FileSystemError> {
        if self.fail_read_file {
            return Err(Self::error());
        }

        Ok(self.read_contents.clone())
    }

    fn write_file(
        &self,
        _path: &str,
        _contents: &[u8],
    ) -> Result<(), FileSystemError> {
        if self.fail_write_file {
            return Err(Self::error());
        }

        Ok(())
    }

    fn remove_file(&self, _path: &str) -> Result<(), FileSystemError> {
        if self.fail_remove_file {
            return Err(Self::error());
        }

        Ok(())
    }

    fn create_directory(&self, _path: &str) -> Result<(), FileSystemError> {
        if self.fail_create_directory {
            return Err(Self::error());
        }

        Ok(())
    }

    // Non-recursive directory removal.
    fn remove_directory(&self, _path: &str) -> Result<(), FileSystemError> {
        if self.fail_remove_directory {
            return Err(Self::error());
        }

        Ok(())
    }

    // Recursive directory removal.
    fn remove_directory_all(&self, _path: &str) -> Result<(), FileSystemError> {
        if self.fail_remove_directory_all {
            return Err(Self::error());
        }

        Ok(())
    }

    fn directory_exists(&self, _path: &str) -> bool {
        self.directory_exists
    }
}