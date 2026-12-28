
use crate::{
    domain::globals::globals::{STDERR_LOG_FILE, STDOUT_LOG_FILE},
    ports::{
        i_file_system::{FileSystemError, IFileSystem},
        i_logs_reader::{ILogsReader, LogsReaderError},
    },
};

pub struct LogsReader<F: IFileSystem> {
    pub file_system: F,
}

impl<F: IFileSystem> LogsReader<F> {
    pub fn new(file_system: F) -> Self {
        Self { file_system }
    }

    fn map_error(error: FileSystemError) -> LogsReaderError {
        match error {
            FileSystemError::FileNotFound => LogsReaderError::FileNotFound,
            FileSystemError::PermissionDenied => LogsReaderError::PermissionDenied,
            FileSystemError::InvalidPath => LogsReaderError::InvalidPath,
            FileSystemError::IsDirectory => LogsReaderError::NotAFile,
            error => LogsReaderError::FileReadFailed(error),
        }
    }

    fn read_log(&self, path: String, filename: &str) -> Result<String, LogsReaderError> {
        let file_path = format!("{}/{}", path, filename);

        let contents = self.file_system
            .read_file(&file_path)
            .map_err(Self::map_error)?;

        String::from_utf8(contents).map_err(|_| LogsReaderError::InvalidUtf8)
    }
}

impl<F: IFileSystem> ILogsReader for LogsReader<F> {
    fn read_stdout(&self, path: String) -> Result<String, LogsReaderError> {
        self.read_log(path, STDOUT_LOG_FILE)
    }

    fn read_stderr(&self, path: String) -> Result<String, LogsReaderError> {
        self.read_log(path, STDERR_LOG_FILE)
    }
}
