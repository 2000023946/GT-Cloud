use crate::ports::{
    i_cgroups_os_adapter::{CgroupOsAdapter, CgroupOsError},
    i_file_system::FileSystemError,
};

#[derive(Default, Clone)]
pub struct MockCgroupOsAdapter {
    pub fail_create_dir: bool,
    pub fail_read_file: bool,
    pub fail_write_file: bool,
    pub fail_remove_dir: bool,
    pub fail_remove_all_cgroups: bool,
}

impl MockCgroupOsAdapter {
    pub fn new() -> Self {
        Self::default()
    }

    fn error() -> FileSystemError {
        FileSystemError::Other("Mock failure".to_string())
    }
}

impl CgroupOsAdapter for MockCgroupOsAdapter {
    fn create_dir(&self, _path: &str) -> Result<(), CgroupOsError> {
        if self.fail_create_dir {
            return Err(CgroupOsError::DirectoryCreationFailed(Self::error()));
        }

        Ok(())
    }

    fn read_file(&self, _path: &str) -> Result<String, CgroupOsError> {
        if self.fail_read_file {
            return Err(CgroupOsError::FileReadFailed(Self::error()));
        }

        Ok(String::new())
    }

    fn write_file(
        &self,
        _path: &str,
        _content: &str,
    ) -> Result<(), CgroupOsError> {
        if self.fail_write_file {
            return Err(CgroupOsError::FileWriteFailed(Self::error()));
        }

        Ok(())
    }

    fn remove_dir(&self, _path: &str) -> Result<(), CgroupOsError> {
        if self.fail_remove_dir {
            return Err(CgroupOsError::DirectoryRemovalFailed(Self::error()));
        }

        Ok(())
    }

    fn remove_all_cgroups(&self) -> Result<(), CgroupOsError> {
        if self.fail_remove_all_cgroups {
            return Err(CgroupOsError::DirectoryRemovalFailed(Self::error()));
        }

        Ok(())
    }
}