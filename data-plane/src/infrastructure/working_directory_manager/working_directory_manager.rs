
use crate::{domain::globals::globals::WORKING_DIRECTORY_ROOT, ports::{
    i_file_system::IFileSystem,
    i_working_directory_manager::{
        IWorkingDirectoryManager,
        WorkingDirectoryError,
    },
}};

pub struct WorkingDirectoryManager<F: IFileSystem> {
    pub(crate) root: String,
    pub(crate) file_system: F,
}

impl<F: IFileSystem> WorkingDirectoryManager<F> {
    pub fn new(file_system: F) -> Self {
        Self {
            root: WORKING_DIRECTORY_ROOT.to_string(),
            file_system,
        }
    }

    pub fn with_root(root: String, file_system: F) -> Self {
        Self { root, file_system }
    }
}

impl<F: IFileSystem> IWorkingDirectoryManager for WorkingDirectoryManager<F> {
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
        let directory = self.get_directory(job_id);

        self.file_system
            .create_directory(&directory)
            .map_err(WorkingDirectoryError::DirectoryCreationFailed)?;

        Ok(directory)
    }
}
