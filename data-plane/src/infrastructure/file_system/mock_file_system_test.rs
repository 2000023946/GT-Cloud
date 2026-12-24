use crate::{
    infrastructure::file_system::mock_file_system::MockFileSystem, ports::i_file_system::{FileSystemError, IFileSystem},
};

#[test]
fn read_file_succeeds() {
    let file_system = MockFileSystem {
        read_contents: b"test contents".to_vec(),
        ..Default::default()
    };

    let result = file_system.read_file("/mock/file.txt");

    assert_eq!(result.unwrap(), b"test contents".to_vec());
}

#[test]
fn read_file_fails() {
    let file_system = MockFileSystem {
        fail_read_file: true,
        ..Default::default()
    };

    let result = file_system.read_file("/mock/file.txt");

    assert!(matches!(
        result,
        Err(FileSystemError::Other(_))
    ));
}

#[test]
fn write_file_succeeds() {
    let file_system = MockFileSystem::new();

    assert!(file_system
        .write_file("/mock/file.txt", b"test contents")
        .is_ok());
}

#[test]
fn write_file_fails() {
    let file_system = MockFileSystem {
        fail_write_file: true,
        ..Default::default()
    };

    assert!(matches!(
        file_system.write_file("/mock/file.txt", b"test contents"),
        Err(FileSystemError::Other(_))
    ));
}

#[test]
fn remove_file_succeeds() {
    let file_system = MockFileSystem::new();

    assert!(file_system.remove_file("/mock/file.txt").is_ok());
}

#[test]
fn remove_file_fails() {
    let file_system = MockFileSystem {
        fail_remove_file: true,
        ..Default::default()
    };

    assert!(matches!(
        file_system.remove_file("/mock/file.txt"),
        Err(FileSystemError::Other(_))
    ));
}

#[test]
fn create_directory_succeeds() {
    let file_system = MockFileSystem::new();

    assert!(file_system.create_directory("/mock/directory").is_ok());
}

#[test]
fn create_directory_fails() {
    let file_system = MockFileSystem {
        fail_create_directory: true,
        ..Default::default()
    };

    assert!(matches!(
        file_system.create_directory("/mock/directory"),
        Err(FileSystemError::Other(_))
    ));
}

#[test]
fn remove_directory_succeeds() {
    let file_system = MockFileSystem::new();

    assert!(file_system.remove_directory("/mock/directory").is_ok());
}

#[test]
fn remove_directory_fails() {
    let file_system = MockFileSystem {
        fail_remove_directory: true,
        ..Default::default()
    };

    assert!(matches!(
        file_system.remove_directory("/mock/directory"),
        Err(FileSystemError::Other(_))
    ));
}

#[test]
fn remove_directory_all_succeeds() {
    let file_system = MockFileSystem::new();

    assert!(file_system
        .remove_directory_all("/mock/directory")
        .is_ok());
}

#[test]
fn remove_directory_all_fails() {
    let file_system = MockFileSystem {
        fail_remove_directory_all: true,
        ..Default::default()
    };

    assert!(matches!(
        file_system.remove_directory_all("/mock/directory"),
        Err(FileSystemError::Other(_))
    ));
}

#[test]
fn directory_exists_returns_true() {
    let file_system = MockFileSystem {
        directory_exists: true,
        ..Default::default()
    };

    assert!(file_system.directory_exists("/mock/directory"));
}

#[test]
fn directory_exists_returns_false() {
    let file_system = MockFileSystem::new();

    assert!(!file_system.directory_exists("/mock/directory"));
}