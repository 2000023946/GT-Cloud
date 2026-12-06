use std::io::Write;

/// Abstraction over cgroup filesystem operations.
///
/// Allows unit tests to inject a mock without touching real /sys/fs/cgroup.
pub trait CgroupOsAdapter {
    fn create_dir(&self, path: &str) -> Result<(), String>;
    fn write_file(&self, path: &str, content: &str) -> Result<(), String>;
    fn remove_dir(&self, path: &str) -> Result<(), String>;
}

/// Production implementation — writes to the real cgroup v2 filesystem.
#[derive(Clone)]
pub struct LinuxCgroupOsAdapter;

impl CgroupOsAdapter for LinuxCgroupOsAdapter {
    fn create_dir(&self, path: &str) -> Result<(), String> {
        std::fs::create_dir_all(path)
            .map_err(|e| format!("Failed to create cgroup dir {}: {}", path, e))
    }


    fn write_file(&self, path: &str, content: &str) -> Result<(), String> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .open(path)
            .map_err(|e| format!("OPEN FAILED: {}", e))?;

        file.write_all(content.as_bytes())
            .map_err(|e| format!("WRITE FAILED: {}", e))?;
        Ok(())
    }

    fn remove_dir(&self, path: &str) -> Result<(), String> {
        if std::path::Path::new(path).exists() {
            std::fs::remove_dir(path)
                .map_err(|e| format!("Failed to remove cgroup dir {}: {}", path, e))
        } else {
            Ok(())
        }
    }
}
