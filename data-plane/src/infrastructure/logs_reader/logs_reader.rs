use crate::ports::{i_file_reader::IFileReader, i_logs_reader::ILogsReader};

pub struct LogsReader<R: IFileReader> {
    pub file_reader: R,
}

impl<R: IFileReader> ILogsReader for LogsReader<R> {

    fn read_stdout(&self, path: String) -> Result<String, String> {
        let file_path = path + "/stdout.txt";

        println!("[LogsReader] Reading stdout from: {}", file_path);

        match self.file_reader.read(file_path.clone()) {
            Ok(content) => {
                println!("[LogsReader] Successfully read stdout.");
                println!("[LogsReader] stdout contents: {:?}", content);
                Ok(content)
            },
            Err(error) => {
                println!("[LogsReader] Failed to read stdout: {}", error);
                Err(error.to_string())
            }
        }
    }

    fn read_stderr(&self, path: String) -> Result<String, String> {
        let file_path = path + "/stderr.txt";

        println!("[LogsReader] Reading stderr from: {}", file_path);

        match self.file_reader.read(file_path.clone()) {
            Ok(content) => {
                println!("[LogsReader] Successfully read stderr.");
                println!("[LogsReader] stderr contents: {:?}", content);
                Ok(content)
            },
            Err(error) => {
                println!("[LogsReader] Failed to read stderr: {}", error);
                Err(error.to_string())
            }
        }
    }
}