
use crate::{
    infrastructure::{
        file_system::mock_file_system::MockFileSystem,
        resource_reader::resource_reader::ResourceReader,
    },
    ports::{
        i_file_system::FileSystemError,
        i_resource_reader::{IResourceReader, ResourceReaderError},
    },
};

// --------------------------------------------------
// CPU TESTS
// --------------------------------------------------

#[test]
fn read_cpu_succeeds() {
    let file_system = MockFileSystem {
        read_contents: b"usage_usec 250000\nuser_usec 100000\n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert_eq!(
        reader.read_cpu("/sys/fs/cgroup/job-1".to_string()).unwrap(),
        250000.0
    );
}

#[test]
fn read_cpu_succeeds_when_usage_is_not_first_line() {
    let file_system = MockFileSystem {
        read_contents: b"user_usec 100000\nsystem_usec 50000\nusage_usec 250000\n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert_eq!(
        reader.read_cpu("/sys/fs/cgroup/job-1".to_string()).unwrap(),
        250000.0
    );
}

#[test]
fn read_cpu_fails_when_usage_usec_is_missing() {
    let file_system = MockFileSystem {
        read_contents: b"user_usec 100000\nsystem_usec 50000\n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert!(matches!(
        reader.read_cpu("/sys/fs/cgroup/job-1".to_string()),
        Err(ResourceReaderError::InvalidResourceValue)
    ));
}

#[test]
fn read_cpu_fails_when_file_is_empty() {
    let file_system = MockFileSystem {
        read_contents: vec![],
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert!(matches!(
        reader.read_cpu("/sys/fs/cgroup/job-1".to_string()),
        Err(ResourceReaderError::InvalidResourceValue)
    ));
}

#[test]
fn read_cpu_fails_when_usage_usec_has_no_value() {
    let file_system = MockFileSystem {
        read_contents: b"usage_usec\n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert!(matches!(
        reader.read_cpu("/sys/fs/cgroup/job-1".to_string()),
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

    assert!(matches!(
        reader.read_cpu("/sys/fs/cgroup/job-1".to_string()),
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

    assert!(matches!(
        reader.read_cpu("/sys/fs/cgroup/job-1".to_string()),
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

    assert!(matches!(
        reader.read_cpu("/sys/fs/cgroup/job-1".to_string()),
        Err(ResourceReaderError::InvalidUtf8)
    ));
}

// --------------------------------------------------
// MEMORY TESTS
// --------------------------------------------------

#[test]
fn read_memory_succeeds() {
    let file_system = MockFileSystem {
        read_contents: b"1048576\n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert_eq!(
        reader.read_memory("/sys/fs/cgroup/job-1".to_string()).unwrap(),
        1048576.0
    );
}

#[test]
fn read_memory_succeeds_with_surrounding_whitespace() {
    let file_system = MockFileSystem {
        read_contents: b"  1048576  \n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert_eq!(
        reader.read_memory("/sys/fs/cgroup/job-1".to_string()).unwrap(),
        1048576.0
    );
}

#[test]
fn read_memory_fails_when_value_is_invalid() {
    let file_system = MockFileSystem {
        read_contents: b"not-a-number\n".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert!(matches!(
        reader.read_memory("/sys/fs/cgroup/job-1".to_string()),
        Err(ResourceReaderError::InvalidResourceValue)
    ));
}

#[test]
fn read_memory_fails_when_file_is_empty() {
    let file_system = MockFileSystem {
        read_contents: vec![],
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert!(matches!(
        reader.read_memory("/sys/fs/cgroup/job-1".to_string()),
        Err(ResourceReaderError::InvalidResourceValue)
    ));
}

#[test]
fn read_memory_fails_when_file_contains_only_whitespace() {
    let file_system = MockFileSystem {
        read_contents: b"   \n\t  ".to_vec(),
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert!(matches!(
        reader.read_memory("/sys/fs/cgroup/job-1".to_string()),
        Err(ResourceReaderError::InvalidResourceValue)
    ));
}

#[test]
fn read_memory_fails_when_filesystem_read_fails() {
    let file_system = MockFileSystem {
        fail_read_file: true,
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert!(matches!(
        reader.read_memory("/sys/fs/cgroup/job-1".to_string()),
        Err(ResourceReaderError::FileReadFailed(
            FileSystemError::Other(_)
        ))
    ));
}

#[test]
fn read_memory_fails_when_contents_are_invalid_utf8() {
    let file_system = MockFileSystem {
        read_contents: vec![0xFF, 0xFE],
        ..Default::default()
    };

    let reader = ResourceReader::new(file_system);

    assert!(matches!(
        reader.read_memory("/sys/fs/cgroup/job-1".to_string()),
        Err(ResourceReaderError::InvalidUtf8)
    ));
}
