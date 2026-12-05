use crate::ports::{
    i_file_reader::IFileReader,
    i_resource_reader::IResourceReader,
};

pub struct ResourceReader<F: IFileReader> {
    pub file_reader: F,
}

impl<F: IFileReader> ResourceReader<F> {
    pub fn new(file_reader: F) -> Self {
        Self { file_reader }
    }
}

impl<F: IFileReader> IResourceReader for ResourceReader<F> {
    fn read_cpu(&self, path: String) -> Result<f64, String> {
        let content = self.file_reader.read(format!("{}/cpu.stat", path))?;

        content
            .lines()
            .find_map(|line| {
                let mut parts = line.split_whitespace();

                let key = parts.next()?;
                let value = parts.next()?;

                if key == "usage_usec" {
                    value.parse::<f64>().ok()
                } else {
                    None
                }
            })
            .ok_or_else(|| "Could not find or parse usage_usec in cpu.stat".to_string())
    }

    fn read_memory(&self, path: String) -> Result<f64, String> {
        let content = self.file_reader.read(format!("{}/memory.current", path))?;

        content
            .trim()
            .parse::<f64>()
            .map_err(|error| error.to_string())
    }
}