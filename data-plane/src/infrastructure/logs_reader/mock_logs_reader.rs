
use crate::ports::{
    i_file_system::FileSystemError,
    i_logs_reader::{ILogsReader, LogsReaderError},
};

#[derive(Default, Clone)]
pub struct MockLogsReader {
    pub fail_read_stdout: bool,
    pub fail_read_stderr: bool,
    pub stdout_contents: String,
    pub stderr_contents: String,
}

impl MockLogsReader {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ILogsReader for MockLogsReader {
    fn read_stdout(&self, _path: String) -> Result<String, LogsReaderError> {
        if self.fail_read_stdout {
            return Err(LogsReaderError::FileReadFailed(
                FileSystemError::Other("Mock stdout read failure".to_string()),
            ));
        }

        Ok(self.stdout_contents.clone())
    }

    fn read_stderr(&self, _path: String) -> Result<String, LogsReaderError> {
        if self.fail_read_stderr {
            return Err(LogsReaderError::FileReadFailed(
                FileSystemError::Other("Mock stderr read failure".to_string()),
            ));
        }

        Ok(self.stderr_contents.clone())
    }
}
