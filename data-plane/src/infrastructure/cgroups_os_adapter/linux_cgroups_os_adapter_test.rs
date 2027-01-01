use crate::{
    infrastructure::cgroups_os_adapter::linux_cgroups_os_adapter::LinuxCgroupOsAdapter,
    ports::{
        i_cgroups_os_adapter::{CgroupOsAdapter, CgroupOsError},
        i_file_system::{FileSystemError, IFileSystem},
    },
};

#[derive(Clone, Default)]
struct MockFileSystem {
    fail_create_directory: bool,
    fail_read_file: bool,
    fail_write_file: bool,
    fail_remove_directory: bool,
    fail_remove_file: bool,
    fail_remove_directory_all: bool,
    directory_exists: bool,
    read_contents: Vec<u8>,
}

impl MockFileSystem {
    fn error() -> FileSystemError {
        FileSystemError::Other("Mock filesystem failure".to_string())
    }
}

impl IFileSystem for MockFileSystem {
    fn create_directory(&self, _path: &str) -> Result<(), FileSystemError> {
        if self.fail_create_directory {
            return Err(Self::error());
        }

        Ok(())
    }

    fn read_file(&self, _path: &str) -> Result<Vec<u8>, FileSystemError> {
        if self.fail_read_file {
            return Err(Self::error());
        }

        Ok(self.read_contents.clone())
    }

    fn write_file(&self, _path: &str, _contents: &[u8]) -> Result<(), FileSystemError> {
        if self.fail_write_file {
            return Err(Self::error());
        }

        Ok(())
    }

    fn remove_file(&self, _path: &str) -> Result<(), FileSystemError> {
        if self.fail_remove_file {
            return Err(Self::error());
        }

        Ok(())
    }

    fn remove_directory(&self, _path: &str) -> Result<(), FileSystemError> {
        if self.fail_remove_directory {
            return Err(Self::error());
        }

        Ok(())
    }

    fn remove_directory_all(&self, _path: &str) -> Result<(), FileSystemError> {
        if self.fail_remove_directory_all {
            return Err(Self::error());
        }

        Ok(())
    }

    fn directory_exists(&self, _path: &str) -> bool {
        self.directory_exists
    }
}

fn create_adapter() -> LinuxCgroupOsAdapter<MockFileSystem> {
    LinuxCgroupOsAdapter::new(MockFileSystem::default())
}

#[test]
fn create_dir_succeeds() {
    let adapter = create_adapter();

    assert!(adapter.create_dir("/mock/cgroup").is_ok());
}

#[test]
fn create_dir_fails() {
    let adapter = LinuxCgroupOsAdapter::new(MockFileSystem {
        fail_create_directory: true,
        ..Default::default()
    });

    assert!(matches!(
        adapter.create_dir("/mock/cgroup"),
        Err(CgroupOsError::DirectoryCreationFailed(_))
    ));
}

#[test]
fn read_file_succeeds() {
    let adapter = LinuxCgroupOsAdapter::new(MockFileSystem {
        read_contents: b"1234\n5678\n".to_vec(),
        ..Default::default()
    });

    let result = adapter.read_file("/mock/cgroup/cgroup.procs");

    assert_eq!(result.unwrap(), "1234\n5678\n");
}

#[test]
fn read_file_fails_when_filesystem_fails() {
    let adapter = LinuxCgroupOsAdapter::new(MockFileSystem {
        fail_read_file: true,
        ..Default::default()
    });

    assert!(matches!(
        adapter.read_file("/mock/cgroup/cgroup.procs"),
        Err(CgroupOsError::FileReadFailed(_))
    ));
}

#[test]
fn read_file_fails_when_contents_are_not_valid_utf8() {
    let adapter = LinuxCgroupOsAdapter::new(MockFileSystem {
        read_contents: vec![0xFF, 0xFE],
        ..Default::default()
    });

    assert!(matches!(
        adapter.read_file("/mock/cgroup/cgroup.procs"),
        Err(CgroupOsError::FileReadFailed(FileSystemError::Other(_)))
    ));
}

#[test]
fn write_file_succeeds() {
    let adapter = create_adapter();

    assert!(adapter
        .write_file("/mock/cgroup/memory.max", "536870912")
        .is_ok());
}

#[test]
fn write_file_fails() {
    let adapter = LinuxCgroupOsAdapter::new(MockFileSystem {
        fail_write_file: true,
        ..Default::default()
    });

    assert!(matches!(
        adapter.write_file("/mock/cgroup/memory.max", "536870912"),
        Err(CgroupOsError::FileWriteFailed(_))
    ));
}

#[test]
fn remove_dir_succeeds() {
    let adapter = create_adapter();

    assert!(adapter.remove_dir("/mock/cgroup").is_ok());
}

#[test]
fn remove_dir_fails() {
    let adapter = LinuxCgroupOsAdapter::new(MockFileSystem {
        fail_remove_directory: true,
        ..Default::default()
    });

    assert!(matches!(
        adapter.remove_dir("/mock/cgroup"),
        Err(CgroupOsError::DirectoryRemovalFailed(_))
    ));
}

#[test]
fn remove_all_cgroups_succeeds() {
    let adapter = create_adapter();

    let result = adapter.remove_all_cgroups();

    assert!(result.is_ok());
}
