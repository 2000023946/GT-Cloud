#[cfg(test)]
mod resource_reader_test {
    use std::sync::Mutex;

    use crate::{
        infrastructure::resource_reader::resource_reader::ResourceReader, ports::{i_file_reader::IFileReader, i_resource_reader::IResourceReader},
    };

    struct MockFileReader {
        result: Result<String, String>,
        requested_files: Mutex<Vec<String>>,
    }

    impl MockFileReader {
        fn new(result: Result<String, String>) -> Self {
            Self {
                result,
                requested_files: Mutex::new(Vec::new()),
            }
        }
    }

    impl IFileReader for MockFileReader {
        fn read(&self, file: String) -> Result<String, String> {
            self.requested_files.lock().unwrap().push(file);
            self.result.clone()
        }
    }

    #[test]
    fn test_read_cpu_success() {
        let file_reader = MockFileReader::new(Ok(
            "usage_usec 150000\nuser_usec 100000\nsystem_usec 50000\n".to_string()
        ));

        let resource_reader = ResourceReader::new(file_reader);

        let result = resource_reader.read_cpu(
            "/sys/fs/cgroup/gt-cloud/test-job-1".to_string()
        );

        assert_eq!(result.unwrap(), 150000.0);
    }

    #[test]
    fn test_read_cpu_file_read_failure() {
        let file_reader = MockFileReader::new(
            Err("Failed to read cpu.stat".to_string())
        );

        let resource_reader = ResourceReader::new(file_reader);

        let result = resource_reader.read_cpu(
            "/sys/fs/cgroup/gt-cloud/test-job-1".to_string()
        );

        assert_eq!(result.unwrap_err(), "Failed to read cpu.stat");
    }

    #[test]
    fn test_read_cpu_missing_usage_usec() {
        let file_reader = MockFileReader::new(Ok(
            "user_usec 100000\nsystem_usec 50000\n".to_string()
        ));

        let resource_reader = ResourceReader::new(file_reader);

        let result = resource_reader.read_cpu(
            "/sys/fs/cgroup/gt-cloud/test-job-1".to_string()
        );

        assert_eq!(
            result.unwrap_err(),
            "Could not find or parse usage_usec in cpu.stat"
        );
    }

    #[test]
    fn test_read_cpu_invalid_usage_usec() {
        let file_reader = MockFileReader::new(Ok(
            "usage_usec invalid\n".to_string()
        ));

        let resource_reader = ResourceReader::new(file_reader);

        let result = resource_reader.read_cpu(
            "/sys/fs/cgroup/gt-cloud/test-job-1".to_string()
        );

        assert_eq!(
            result.unwrap_err(),
            "Could not find or parse usage_usec in cpu.stat"
        );
    }

    #[test]
    fn test_read_memory_success() {
        let file_reader = MockFileReader::new(Ok(
            "1048576\n".to_string()
        ));

        let resource_reader = ResourceReader::new(file_reader);

        let result = resource_reader.read_memory(
            "/sys/fs/cgroup/gt-cloud/test-job-1".to_string()
        );

        assert_eq!(result.unwrap(), 1048576.0);
    }

    #[test]
    fn test_read_memory_file_read_failure() {
        let file_reader = MockFileReader::new(
            Err("Failed to read memory.current".to_string())
        );

        let resource_reader = ResourceReader::new(file_reader);

        let result = resource_reader.read_memory(
            "/sys/fs/cgroup/gt-cloud/test-job-1".to_string()
        );

        assert_eq!(result.unwrap_err(), "Failed to read memory.current");
    }

    #[test]
    fn test_read_memory_invalid_content() {
        let file_reader = MockFileReader::new(Ok(
            "invalid".to_string()
        ));

        let resource_reader = ResourceReader::new(file_reader);

        let result = resource_reader.read_memory(
            "/sys/fs/cgroup/gt-cloud/test-job-1".to_string()
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_read_memory_trims_whitespace() {
        let file_reader = MockFileReader::new(Ok(
            "  2048\n".to_string()
        ));

        let resource_reader = ResourceReader::new(file_reader);

        let result = resource_reader.read_memory(
            "/sys/fs/cgroup/gt-cloud/test-job-1".to_string()
        );

        assert_eq!(result.unwrap(), 2048.0);
    }
}