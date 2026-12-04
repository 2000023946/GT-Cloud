
#[cfg(test)]
mod tests {
    use crate::infrastructure::code_repository::code_repository::CodeRepository;
    use super::*;
    use std::{fs, path::PathBuf};
    use crate::ports::i_code_repository::ICodeRepository;
    fn test_path(name: &str) -> String {
        let mut path = std::env::temp_dir();
        path.push(format!("code_repository_test_{}_{}", std::process::id(), name));
        path.to_string_lossy().to_string()
    }

    #[test]
    fn test_create_file() {
        let repository = CodeRepository::new();
        let path = test_path("create_file.bin");
        let code: Vec<u8> = vec![10, 20, 30, 40, 50];

        let result = repository.create(code.clone(), path.clone());

        assert!(result.is_ok());
        assert!(std::path::Path::new(&path).exists());

        let saved_code = fs::read(&path).expect("Failed to read created file");
        assert_eq!(saved_code, code);

        fs::remove_file(&path).expect("Failed to delete test file");
        assert!(!std::path::Path::new(&path).exists());
    }

    #[test]
    fn test_create_empty_file() {
        let repository = CodeRepository::new();
        let path = test_path("empty_file.bin");

        let result = repository.create(vec![], path.clone());

        assert!(result.is_ok());
        assert!(std::path::Path::new(&path).exists());

        let saved_code = fs::read(&path).expect("Failed to read created file");
        assert!(saved_code.is_empty());

        fs::remove_file(&path).expect("Failed to delete test file");
    }

    #[test]
    fn test_create_overwrites_existing_file() {
        let repository = CodeRepository::new();
        let path = test_path("overwrite.bin");

        let original_code = vec![1, 2, 3];
        let updated_code = vec![4, 5, 6, 7];

        repository.create(original_code, path.clone()).unwrap();
        repository.create(updated_code.clone(), path.clone()).unwrap();

        let saved_code = fs::read(&path).expect("Failed to read updated file");
        assert_eq!(saved_code, updated_code);

        fs::remove_file(&path).expect("Failed to delete test file");
    }

    #[test]
    fn test_delete_directory() {
        let repository = CodeRepository::new();
        let path = test_path("delete_directory");

        fs::create_dir_all(&path).expect("Failed to create test directory");

        let file_path = PathBuf::from(&path).join("code.bin");
        fs::write(&file_path, vec![1, 2, 3]).expect("Failed to create test file");

        let result = repository.delete(path.clone());

        assert!(result.is_ok());
        assert!(!std::path::Path::new(&path).exists());
    }

    #[test]
    fn test_delete_missing_directory() {
        let repository = CodeRepository::new();
        let path = test_path("missing_directory");

        let result = repository.delete(path);

        assert!(result.is_err());
    }

    #[test]
    fn test_create_invalid_path_returns_error() {
        let repository = CodeRepository::new();

        // A directory cannot be used as the destination file.
        let directory = test_path("invalid_destination");
        fs::create_dir_all(&directory).expect("Failed to create test directory");

        let result = repository.create(vec![1, 2, 3], directory.clone());

        assert!(result.is_err());

        fs::remove_dir_all(&directory).expect("Failed to clean up test directory");
    }
}
