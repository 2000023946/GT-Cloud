
use crate::{
    infrastructure::{
        file_system::mock_file_system::MockFileSystem,
        logs_reader::logs_reader::LogsReader,
    },
    ports::{
        i_file_system::FileSystemError,
        i_logs_reader::{ILogsReader, LogsReaderError},
    },
};

#[test]
fn read_stdout_succeeds() {
    let file_system = MockFileSystem {
        read_contents: b"stdout log contents".to_vec(),
        ..Default::default()
    };

    let reader = LogsReader::new(file_system);

    let result = reader.read_stdout("/logs/job-1".to_string());

    assert_eq!(result.unwrap(), "stdout log contents");
}

#[test]
fn read_stderr_succeeds() {
    let file_system = MockFileSystem {
        read_contents: b"stderr log contents".to_vec(),
        ..Default::default()
    };

    let reader = LogsReader::new(file_system);

    let result = reader.read_stderr("/logs/job-1".to_string());

    assert_eq!(result.unwrap(), "stderr log contents");
}

#[test]
fn read_stdout_fails_when_file_not_found() {
    let file_system = MockFileSystem {
        fail_read_file: true,
        ..Default::default()
    };

    let reader = LogsReader::new(file_system);

    let result = reader.read_stdout("/logs/job-1".to_string());

    assert!(matches!(
        result,
        Err(LogsReaderError::FileReadFailed(FileSystemError::Other(_)))
    ));
}

#[test]
fn read_stderr_fails_when_file_not_found() {
    let file_system = MockFileSystem {
        fail_read_file: true,
        ..Default::default()
    };

    let reader = LogsReader::new(file_system);

    let result = reader.read_stderr("/logs/job-1".to_string());

    assert!(matches!(
        result,
        Err(LogsReaderError::FileReadFailed(FileSystemError::Other(_)))
    ));
}

#[test]
fn read_stdout_fails_when_contents_are_invalid_utf8() {
    let file_system = MockFileSystem {
        read_contents: vec![0xFF, 0xFE, 0xFD],
        ..Default::default()
    };

    let reader = LogsReader::new(file_system);

    let result = reader.read_stdout("/logs/job-1".to_string());

    assert!(matches!(result, Err(LogsReaderError::InvalidUtf8)));
}

#[test]
fn read_stderr_fails_when_contents_are_invalid_utf8() {
    let file_system = MockFileSystem {
        read_contents: vec![0xFF, 0xFE, 0xFD],
        ..Default::default()
    };

    let reader = LogsReader::new(file_system);

    let result = reader.read_stderr("/logs/job-1".to_string());

    assert!(matches!(result, Err(LogsReaderError::InvalidUtf8)));
}
