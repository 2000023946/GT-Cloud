
use crate::ports::i_resource_reader::{
    IResourceReader,
    ResourceReaderError,
};

use crate::ports::i_file_system::FileSystemError;

#[derive(Default, Clone)]
pub struct MockResourceReader {
    pub fail_read_cpu: bool,
    pub fail_read_memory: bool,
    pub cpu_usage: f64,
    pub memory_usage: f64,
}

impl MockResourceReader {
    pub fn new() -> Self {
        Self::default()
    }
}

impl IResourceReader for MockResourceReader {
    fn read_cpu(&self, _path: String) -> Result<f64, ResourceReaderError> {
        if self.fail_read_cpu {
            return Err(ResourceReaderError::FileReadFailed(
                FileSystemError::Other("Mock CPU read failure".to_string()),
            ));
        }

        Ok(self.cpu_usage)
    }

    fn read_memory(&self, _path: String) -> Result<f64, ResourceReaderError> {
        if self.fail_read_memory {
            return Err(ResourceReaderError::FileReadFailed(
                FileSystemError::Other("Mock memory read failure".to_string()),
            ));
        }

        Ok(self.memory_usage)
    }
}
