use serde::{Deserialize, Serialize};

#[derive(Clone, Debug)]
pub struct App {
    pub id: String,
    pub code_path: String,
    pub command: String,
    pub environment: Vec<(String, String)>,
}
#[derive(Clone, Debug,  Serialize, Deserialize)]
pub enum AppError {
    EmptyId,
    EmptyCodePath,
    EmptyCommand,
}

impl App {
    pub fn new(
        id: String,
        code_path: String,
        command: String,
        environment: Vec<(String, String)>,
    ) -> Result<Self, AppError> {
        if id.trim().is_empty() {
            return Err(AppError::EmptyId);
        }

        if code_path.trim().is_empty() {
            return Err(AppError::EmptyCodePath);
        }

        if command.trim().is_empty() {
            return Err(AppError::EmptyCommand);
        }

        Ok(Self {
            id,
            code_path,
            command,
            environment,
        })
    }
}