use crate::ports::i_code_repository::{
    ICodeRepository,
    CodeRepositoryError,
};
use crate::ports::i_file_system::{FileSystemError, IFileSystem};

use std::path::Path;

pub struct CodeRepository<T: IFileSystem> {
    file_system: T,
}

impl<T: IFileSystem> CodeRepository<T> {
    pub fn new(file_system: T) -> Self {
        Self { file_system }
    }
}

impl<T: IFileSystem> ICodeRepository for CodeRepository<T> {
    fn create(
        &self,
        code: Vec<u8>,
        path: String,
        job_id: String,
    ) -> Result<(), CodeRepositoryError> {
        let file_name = Path::new(&path)
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or(CodeRepositoryError::FileCreationFailed(
                FileSystemError::InvalidPath,
            ))?;

        let destination_path = format!(
            "{}/{}/{}",
            crate::domain::globals::globals::WORKING_DIRECTORY_ROOT
                .trim_end_matches('/'),
            job_id,
            file_name
        );

        println!(
            "[CodeRepository] Creating file at: {}",
            destination_path
        );
        println!(
            "[CodeRepository] File contents length: {} bytes",
            code.len()
        );

        match self.file_system.write_file(&destination_path, &code) {
            Ok(()) => {
                println!("[CodeRepository] File created successfully.");
                Ok(())
            }
            Err(err) => {
                println!(
                    "[CodeRepository] File creation failed: {:?}",
                    err
                );
                Err(CodeRepositoryError::FileCreationFailed(err))
            }
        }
    }

    fn delete(
        &self,
        path: String,
    ) -> Result<(), CodeRepositoryError> {
        self.file_system
            .remove_directory_all(&path)
            .map_err(CodeRepositoryError::FileDeletionFailed)
    }
    
    fn delete_all(&self) -> Result<(), CodeRepositoryError> {
        let working_directory =
            crate::domain::globals::globals::WORKING_DIRECTORY_ROOT;

        println!(
            "[CodeRepository] Deleting all job code from: {}",
            working_directory
        );

        self.file_system
            .remove_directory_all(working_directory)
            .map_err(CodeRepositoryError::FileDeletionFailed)
    }
}