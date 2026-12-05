#[cfg(test)]
mod tests {
    use crate::infrastructure::resource_manager::start_resources::cgroup_os_adapter::{CgroupOsAdapter, LinuxCgroupOsAdapter};

use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_create_dir() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("cgroup");

        let adapter = LinuxCgroupOsAdapter;
        let result = adapter.create_dir(path.to_str().unwrap());

        assert!(result.is_ok());
        assert!(path.exists());
        assert!(path.is_dir());
    }

    #[test]
    fn test_create_dir_nested() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("parent/child");

        let adapter = LinuxCgroupOsAdapter;
        let result = adapter.create_dir(path.to_str().unwrap());

        assert!(result.is_ok());
        assert!(path.exists());
    }

    #[test]
    fn test_write_file() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("memory.max");

        // Simulate an existing cgroup control file.
        fs::write(&path, "").unwrap();

        let adapter = LinuxCgroupOsAdapter;
        let result = adapter.write_file(path.to_str().unwrap(), "512");

        assert!(result.is_ok());
        assert_eq!(fs::read_to_string(path).unwrap(), "512");
    }

    #[test]
    fn test_write_file_invalid_path() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("missing/file");

        let adapter = LinuxCgroupOsAdapter;
        let result = adapter.write_file(path.to_str().unwrap(), "512");

        assert!(result.is_err());

        let error = result.unwrap_err();
        assert!(error.contains("OPEN FAILED"));
    }

    #[test]
    fn test_create_dir_invalid_path() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("file/child");

        fs::write(temp.path().join("file"), "not a directory").unwrap();

        let adapter = LinuxCgroupOsAdapter;
        let result = adapter.create_dir(path.to_str().unwrap());

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Failed to create cgroup dir"));
    }

    #[test]
    fn test_remove_dir() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("cgroup");

        fs::create_dir(&path).unwrap();

        let adapter = LinuxCgroupOsAdapter;
        let result = adapter.remove_dir(path.to_str().unwrap());

        assert!(result.is_ok());
        assert!(!path.exists());
    }

    #[test]
    fn test_remove_nonexistent_dir() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("missing");

        let adapter = LinuxCgroupOsAdapter;
        let result = adapter.remove_dir(path.to_str().unwrap());

        assert!(result.is_ok());
    }

    #[test]
    fn test_remove_nonempty_dir() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("cgroup");

        fs::create_dir(&path).unwrap();
        fs::write(path.join("memory.max"), "512").unwrap();

        let adapter = LinuxCgroupOsAdapter;
        let result = adapter.remove_dir(path.to_str().unwrap());

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Failed to remove cgroup dir"));
    }
}