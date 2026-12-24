
use crate::{
    infrastructure::resource_reader::mock_resource_reader::MockResourceReader,
    ports::{
        i_file_system::FileSystemError,
        i_resource_reader::{IResourceReader, ResourceReaderError},
    },
};

#[test]
fn read_cpu_succeeds() {
    let reader = MockResourceReader {
        cpu_usage: 250000.0,
        ..Default::default()
    };

    let result = reader.read_cpu("/mock/job-1".to_string());

    assert_eq!(result.unwrap(), 250000.0);
}

#[test]
fn read_cpu_fails_when_configured() {
    let reader = MockResourceReader {
        fail_read_cpu: true,
        ..Default::default()
    };

    let result = reader.read_cpu("/mock/job-1".to_string());

    assert!(matches!(
        result,
        Err(ResourceReaderError::FileReadFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn read_memory_succeeds() {
    let reader = MockResourceReader {
        memory_usage: 1048576.0,
        ..Default::default()
    };

    let result = reader.read_memory("/mock/job-1".to_string());

    assert_eq!(result.unwrap(), 1048576.0);
}

#[test]
fn read_memory_fails_when_configured() {
    let reader = MockResourceReader {
        fail_read_memory: true,
        ..Default::default()
    };

    let result = reader.read_memory("/mock/job-1".to_string());

    assert!(matches!(
        result,
        Err(ResourceReaderError::FileReadFailed(
            FileSystemError::Other(_)
        ))
    ));
}
