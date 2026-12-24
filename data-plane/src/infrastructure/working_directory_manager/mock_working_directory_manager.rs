
use crate::ports::{
    i_file_system::FileSystemError,
    i_working_directory_manager::{
        IWorkingDirectoryManager,
        WorkingDirectoryError,
    },
};

#[derive(Clone)]
pub struct MockWorkingDirectoryManager {
    pub root: String,
    pub fail_create_directory: bool,
}

impl Default for MockWorkingDirectoryManager {
    fn default() -> Self {
        Self {
            root: "/mock/working_directory".to_string(),
            fail_create_directory: false,
        }
    }
}

impl MockWorkingDirectoryManager {
    pub fn new() -> Self {
        Self::default()
    }
}

impl IWorkingDirectoryManager for MockWorkingDirectoryManager {
    fn get_directory(&self, job_id: &str) -> String {
        format!("{}/{}", self.root.trim_end_matches('/'), job_id)
    }

    fn get_resource_root(&self) -> String {
        format!("{}/resource", self.root.trim_end_matches('/'))
    }

    fn create_directory(
        &self,
        job_id: &str,
    ) -> Result<String, WorkingDirectoryError> {
        if self.fail_create_directory {
            return Err(WorkingDirectoryError::DirectoryCreationFailed(
                FileSystemError::Other(
                    "Mock directory creation failure".to_string(),
                ),
            ));
        }

        Ok(self.get_directory(job_id))
    }
}
