
use crate::ports::{
    i_file_system::{FileSystemError, IFileSystem},
    i_resource_reader::{IResourceReader, ResourceReaderError},
};

pub struct ResourceReader<F: IFileSystem> {
    pub file_system: F,
}

impl<F: IFileSystem> ResourceReader<F> {
    pub fn new(file_system: F) -> Self {
        Self { file_system }
    }

    fn read_content(&self, path: String) -> Result<String, ResourceReaderError> {
        let bytes = self.file_system
            .read_file(&path)
            .map_err(Self::map_error)?;

        String::from_utf8(bytes).map_err(|_| ResourceReaderError::InvalidUtf8)
    }

    fn map_error(error: FileSystemError) -> ResourceReaderError {
        match error {
            FileSystemError::FileNotFound => ResourceReaderError::FileNotFound,
            FileSystemError::PermissionDenied => ResourceReaderError::PermissionDenied,
            FileSystemError::InvalidPath => ResourceReaderError::InvalidPath,
            error => ResourceReaderError::FileReadFailed(error),
        }
    }
}

impl<F: IFileSystem> IResourceReader for ResourceReader<F> {
    fn read_cpu(&self, path: String) -> Result<f64, ResourceReaderError> {
        let content = self.read_content(format!("{}/cpu.stat", path))?;

        content
            .lines()
            .find_map(|line| {
                let mut parts = line.split_whitespace();

                let key = parts.next()?;
                let value = parts.next()?;

                if key == "usage_usec" {
                    Some(
                        value.parse::<f64>()
                            .map_err(|_| ResourceReaderError::InvalidResourceValue)
                    )
                } else {
                    None
                }
            })
            .unwrap_or(Err(ResourceReaderError::InvalidResourceValue))
    }

    fn read_memory(&self, path: String) -> Result<f64, ResourceReaderError> {
        let content = self.read_content(format!("{}/memory.current", path))?;

        content
            .trim()
            .parse::<f64>()
            .map_err(|_| ResourceReaderError::InvalidResourceValue)
    }
}
