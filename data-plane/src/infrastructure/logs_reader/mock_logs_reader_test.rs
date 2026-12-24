
use crate::{
    infrastructure::logs_reader::mock_logs_reader::MockLogsReader,
    ports::{
        i_file_system::FileSystemError,
        i_logs_reader::{ILogsReader, LogsReaderError},
    },
};

#[test]
fn read_stdout_succeeds() {
    let reader = MockLogsReader {
        stdout_contents: "Application started".to_string(),
        ..Default::default()
    };

    let result = reader.read_stdout("/mock/job-1".to_string());

    assert_eq!(result.unwrap(), "Application started");
}

#[test]
fn read_stdout_fails_when_configured() {
    let reader = MockLogsReader {
        fail_read_stdout: true,
        ..Default::default()
    };

    let result = reader.read_stdout("/mock/job-1".to_string());

    assert!(matches!(
        result,
        Err(LogsReaderError::FileReadFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn read_stderr_succeeds() {
    let reader = MockLogsReader {
        stderr_contents: "Application error".to_string(),
        ..Default::default()
    };

    let result = reader.read_stderr("/mock/job-1".to_string());

    assert_eq!(result.unwrap(), "Application error");
}

#[test]
fn read_stderr_fails_when_configured() {
    let reader = MockLogsReader {
        fail_read_stderr: true,
        ..Default::default()
    };

    let result = reader.read_stderr("/mock/job-1".to_string());

    assert!(matches!(
        result,
        Err(LogsReaderError::FileReadFailed(
            FileSystemError::Other(_)
        ))
    ));
}
