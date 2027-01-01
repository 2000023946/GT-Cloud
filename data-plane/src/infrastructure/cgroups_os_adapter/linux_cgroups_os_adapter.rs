use crate::{domain::globals::globals::GT_CLOUD_CGROUP, ports::{i_cgroups_os_adapter::{CgroupOsAdapter, CgroupOsError}, i_file_system::{FileSystemError, IFileSystem}}};




#[derive(Clone)]
pub struct LinuxCgroupOsAdapter<F: IFileSystem> {
    pub(crate) file_system: F,
}

impl<F: IFileSystem> LinuxCgroupOsAdapter<F> {
    pub fn new(file_system: F) -> Self {
        Self { file_system }
    }
}

impl<F: IFileSystem> CgroupOsAdapter for LinuxCgroupOsAdapter<F> {
    fn create_dir(&self, path: &str) -> Result<(), CgroupOsError> {
        self.file_system
            .create_directory(path)
            .map_err(CgroupOsError::DirectoryCreationFailed)
    }

    fn read_file(&self, path: &str) -> Result<String, CgroupOsError> {
        let bytes = self.file_system
            .read_file(path)
            .map_err(CgroupOsError::FileReadFailed)?;

        String::from_utf8(bytes).map_err(|_| {
            CgroupOsError::FileReadFailed(
                FileSystemError::Other(
                    "File contents were not valid UTF-8".to_string(),
                ),
            )
        })
    }

    fn write_file(
        &self,
        path: &str,
        content: &str,
    ) -> Result<(), CgroupOsError> {
        self.file_system
            .write_file(path, content.as_bytes())
            .map_err(CgroupOsError::FileWriteFailed)
    }

    fn remove_dir(&self, path: &str) -> Result<(), CgroupOsError> {
        self.file_system
            .remove_directory(path)
            .map_err(CgroupOsError::DirectoryRemovalFailed)
    }
    
    fn remove_all_cgroups(&self) -> Result<(), CgroupOsError> {
        self.file_system
            .remove_directory(GT_CLOUD_CGROUP)
            .map_err(CgroupOsError::DirectoryRemovalFailed)
    }
}
