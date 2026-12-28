use std::fs;

use crate::{
    infrastructure::file_system::real_file_system::RealFileSystem,
    ports::i_file_system::{FileSystemError, IFileSystem},
};

#[test]
fn remove_directory_succeeds_when_directory_is_empty() {
    let file_system = RealFileSystem::new();
    let path = "/tmp/test_remove_empty_directory";

    fs::create_dir_all(path).unwrap();

    let result = file_system.remove_directory(path);

    assert!(result.is_ok());
    assert!(!std::path::Path::new(path).exists());
}

#[test]
fn remove_directory_fails_when_directory_is_not_empty() {
    let file_system = RealFileSystem::new();
    let path = "/tmp/test_remove_non_empty_directory";
    let nested = format!("{}/nested.txt", path);

    fs::create_dir_all(path).unwrap();
    fs::write(&nested, "test").unwrap();

    let result = file_system.remove_directory(path);

    dbg!(&result);

    assert!(matches!(
        result,
        Err(FileSystemError::DirectoryNotEmpty)
    ));

    fs::remove_dir_all(path).unwrap();
}

#[test]
fn remove_directory_all_succeeds_with_nested_contents() {
    let file_system = RealFileSystem::new();
    let path = "/tmp/test_remove_directory_all";
    let nested_directory = format!("{}/nested", path);
    let nested_file = format!("{}/nested/file.txt", path);

    fs::create_dir_all(&nested_directory).unwrap();
    fs::write(&nested_file, "test").unwrap();

    let result = file_system.remove_directory_all(path);

    assert!(result.is_ok());
    assert!(!std::path::Path::new(path).exists());
}

#[test]
fn remove_directory_all_fails_when_directory_does_not_exist() {
    let file_system = RealFileSystem::new();
    let path = "/tmp/test_missing_directory_all";

    // Ensure the directory does not already exist.
    let _ = fs::remove_dir_all(path);

    let result = file_system.remove_directory_all(path);

    assert!(matches!(
        result,
        Err(FileSystemError::FileNotFound)
    ));
}