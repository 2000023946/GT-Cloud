
use crate::{
    infrastructure::{
        file_system::mock_file_system::MockFileSystem,
        resource_reader::resource_reader::ResourceReader,
    },
    ports::{
        i_resource_reader::{IResourceReader, ResourceReaderError},
        i_file_system::FileSystemError,
    },
};

#[test]
fn read_cpu_succeeds() {
    let file_system = MockFileSystem {
        read_contents: b"usage_usec 250000\nuser_usec 100000\n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    let result = reader.read_cpu("/sys/fs/cgroup/job-1".to_string());

    assert_eq!(result.unwrap(), 250000.0);
}

#[test]
fn read_cpu_fails_when_usage_usec_is_missing() {
    let file_system = MockFileSystem {
        read_contents: b"user_usec 100000\nsystem_usec 50000\n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    let result = reader.read_cpu("/sys/fs/cgroup/job-1".to_string());

    assert!(matches!(
        result,
        Err(ResourceReaderError::InvalidResourceValue)
    ));
}

#[test]
fn read_cpu_fails_when_usage_usec_is_invalid() {
    let file_system = MockFileSystem {
        read_contents: b"usage_usec invalid\n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    let result = reader.read_cpu("/sys/fs/cgroup/job-1".to_string());

    assert!(matches!(
        result,
        Err(ResourceReaderError::InvalidResourceValue)
    ));
}

#[test]
fn read_memory_succeeds() {
    let file_system = MockFileSystem {
        read_contents: b"1048576\n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    let result = reader.read_memory("/sys/fs/cgroup/job-1".to_string());

    assert_eq!(result.unwrap(), 1048576.0);
}

#[test]
fn read_memory_fails_when_value_is_invalid() {
    let file_system = MockFileSystem {
        read_contents: b"not-a-number\n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    let result = reader.read_memory("/sys/fs/cgroup/job-1".to_string());

    assert!(matches!(
        result,
        Err(ResourceReaderError::InvalidResourceValue)
    ));
}

#[test]
fn read_cpu_fails_when_filesystem_read_fails() {
    let file_system = MockFileSystem {
        fail_read_file: true,
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    let result = reader.read_cpu("/sys/fs/cgroup/job-1".to_string());

    assert!(matches!(
        result,
        Err(ResourceReaderError::FileReadFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn read_memory_fails_when_filesystem_read_fails() {
    let file_system = MockFileSystem {
        fail_read_file: true,
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    let result = reader.read_memory("/sys/fs/cgroup/job-1".to_string());

    assert!(matches!(
        result,
        Err(ResourceReaderError::FileReadFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn read_cpu_fails_when_contents_are_invalid_utf8() {
    let file_system = MockFileSystem {
        read_contents: vec![0xFF, 0xFE],
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    let result = reader.read_cpu("/sys/fs/cgroup/job-1".to_string());

    assert!(matches!(
        result,
        Err(ResourceReaderError::InvalidUtf8)
    ));
}

#[test]
fn read_memory_fails_when_contents_are_invalid_utf8() {
    let file_system = MockFileSystem {
        read_contents: vec![0xFF, 0xFE],
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    let result = reader.read_memory("/sys/fs/cgroup/job-1".to_string());

    assert!(matches!(
        result,
        Err(ResourceReaderError::InvalidUtf8)
    ));
}
