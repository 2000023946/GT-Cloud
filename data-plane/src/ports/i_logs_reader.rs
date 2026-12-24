use crate::ports::i_file_system::FileSystemError;

#[derive(Debug)]
pub enum LogsReaderError {
    FileNotFound,
    PermissionDenied,
    InvalidPath,
    NotAFile,
    InvalidUtf8,
    FileReadFailed(FileSystemError),
}

pub trait ILogsReader {
    fn read_stdout(&self, path: String) -> Result<String, LogsReaderError>;
    fn read_stderr(&self, path: String) -> Result<String, LogsReaderError>;
}