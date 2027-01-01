use std::fs;

use crate::{
    infrastructure::file_system::real_file_system::RealFileSystem,
    ports::i_file_system::{FileSystemError, IFileSystem},
};

use std::sync::atomic::{AtomicUsize, Ordering};

static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn create_test_directory(name: &str) -> String {
    let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);

    let path = format!(
        "/tmp/gt_cloud_real_fs_{}_{}_{}",
        name,
        std::process::id(),
        id
    );

    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn read_file_returns_contents() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("read");
    let path = format!("{}/test.txt", directory);

    fs::write(&path, b"hello world").unwrap();

    let result = file_system.read_file(&path);

    assert_eq!(result.unwrap(), b"hello world");

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn read_file_fails_when_file_does_not_exist() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("missing_read");
    let path = format!("{}/missing.txt", directory);

    let result = file_system.read_file(&path);

    assert!(matches!(
        result,
        Err(FileSystemError::FileNotFound)
    ));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn write_file_creates_parent_directories() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("nested_write");
    let path = format!("{}/one/two/three/test.txt", directory);

    let result = file_system.write_file(&path, b"test contents");

    assert!(result.is_ok());
    assert_eq!(fs::read(&path).unwrap(), b"test contents");

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn write_file_overwrites_existing_contents() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("overwrite");
    let path = format!("{}/test.txt", directory);

    file_system.write_file(&path, b"first").unwrap();
    file_system.write_file(&path, b"second").unwrap();

    assert_eq!(fs::read(&path).unwrap(), b"second");

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn write_file_creates_file_in_existing_directory() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("existing");
    let path = format!("{}/test.txt", directory);

    assert!(file_system.write_file(&path, b"created").is_ok());
    assert!(std::path::Path::new(&path).is_file());

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn remove_file_deletes_existing_file() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("remove_file");
    let path = format!("{}/test.txt", directory);

    fs::write(&path, b"test").unwrap();

    assert!(file_system.remove_file(&path).is_ok());
    assert!(!std::path::Path::new(&path).exists());

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn remove_file_fails_when_file_does_not_exist() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("missing_file");
    let path = format!("{}/missing.txt", directory);

    let result = file_system.remove_file(&path);

    assert!(matches!(
        result,
        Err(FileSystemError::FileNotFound)
    ));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn create_directory_creates_nested_directories() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("create_nested");
    let path = format!("{}/one/two/three", directory);

    assert!(file_system.create_directory(&path).is_ok());
    assert!(std::path::Path::new(&path).is_dir());

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn create_directory_succeeds_when_directory_already_exists() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("create_existing");

    assert!(file_system.create_directory(&directory).is_ok());
    assert!(file_system.directory_exists(&directory));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn directory_exists_returns_true_for_existing_directory() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("exists");

    assert!(file_system.directory_exists(&directory));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn directory_exists_returns_false_for_missing_directory() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("not_exists");
    let missing = format!("{}/missing", directory);

    assert!(!file_system.directory_exists(&missing));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn directory_exists_returns_false_for_regular_file() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("file_not_directory");
    let path = format!("{}/test.txt", directory);

    fs::write(&path, b"test").unwrap();

    assert!(!file_system.directory_exists(&path));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn remove_directory_succeeds_when_directory_is_empty() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("remove_empty");
    let path = format!("{}/empty", directory);

    fs::create_dir(&path).unwrap();

    assert!(file_system.remove_directory(&path).is_ok());
    assert!(!std::path::Path::new(&path).exists());

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn remove_directory_fails_when_directory_is_not_empty() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("remove_nonempty");
    let path = format!("{}/nonempty", directory);

    fs::create_dir_all(&path).unwrap();
    fs::write(format!("{}/test.txt", path), b"test").unwrap();

    let result = file_system.remove_directory(&path);

    assert!(matches!(
        result,
        Err(FileSystemError::DirectoryNotEmpty)
    ));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn remove_directory_all_succeeds_with_nested_contents() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("remove_all");
    let path = format!("{}/nested/one/two", directory);

    fs::create_dir_all(&path).unwrap();
    fs::write(format!("{}/test.txt", path), b"test").unwrap();

    let result = file_system.remove_directory_all(&format!("{}/nested", directory));

    assert!(result.is_ok());
    assert!(!std::path::Path::new(&format!("{}/nested", directory)).exists());

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn remove_directory_all_fails_when_directory_does_not_exist() {
    let file_system = RealFileSystem::new();
    let directory = create_test_directory("remove_missing_all");
    let path = format!("{}/missing", directory);

    let result = file_system.remove_directory_all(&path);

    assert!(matches!(
        result,
        Err(FileSystemError::FileNotFound)
    ));

    fs::remove_dir_all(directory).unwrap();
}