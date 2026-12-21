use crate::ports::i_code_repository::{
    ICodeRepository,
    CodeRepositoryError,
};
use crate::ports::i_file_system::IFileSystem;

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
    ) -> Result<(), CodeRepositoryError> {
        println!("[CodeRepository] Creating file at: {}", path);
        println!(
            "[CodeRepository] File contents length: {} bytes",
            code.len()
        );

        match self.file_system.write_file(&path, &code) {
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
}