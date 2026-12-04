use std::fs;

use crate::ports::i_code_repository::ICodeRepository;
pub struct CodeRepository {

}

impl CodeRepository {
    pub fn new() -> Self {
        Self{}
    }
}

impl ICodeRepository for  CodeRepository {

    fn create(&self, code: Vec<u8>, path: String) -> Result<(), String> {
        // save code file to disk on path
        match fs::write(path, code) {
            Ok(_) => {return Ok(())},
            Err(error) => {return Err(error.to_string())}
        }
    }
    fn delete(&self, path: String) -> Result<(), String> {
        match fs::remove_dir_all(path).map_err(|e| e.to_string()) {
            Ok(_) => {return Ok(())},
            Err(error) => {return Err(error.to_string())}
        }
    }
}