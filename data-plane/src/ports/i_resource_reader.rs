
use crate::ports::i_file_system::FileSystemError;

#[derive(Debug)]
pub enum ResourceReaderError {
    FileNotFound,
    PermissionDenied,
    InvalidPath,
    InvalidUtf8,
    InvalidResourceValue,
    FileReadFailed(FileSystemError),
}

pub trait IResourceReader {
    fn read_cpu(&self, path: String) -> Result<f64, ResourceReaderError>;

    fn read_memory(&self, path: String) -> Result<f64, ResourceReaderError>;
}
