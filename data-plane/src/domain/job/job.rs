
use serde::{Serialize, Deserialize};

use crate::domain::{app::{App, app::AppError}, job::JobStatus, resource::{Resource, resource::ResourceError}};

#[derive(Clone, Debug)]
pub struct Job {
    pub id: String,
    pub app: App,
    pub name: String,
    pub status: JobStatus,
    pub resources: Resource,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum JobError {
    ResourceError(ResourceError),
    AppError(AppError),
    EmptyId,
    EmptyName,
}

impl Job {
    pub fn new(
        id: String,
        name: String,
        cpu: f32,
        memory: f32,
        path: String,
        command: String,
        environment: Vec<(String, String)>,
    ) -> Result<Self, JobError> {

        // Validate Job properties
        if id.trim().is_empty() {
            return Err(JobError::EmptyId);
        }

        if name.trim().is_empty() {
            return Err(JobError::EmptyName);
        }

        // Create App
        let app = App::new(
            id.clone(),
            path,
            command,
            environment,
        )
        .map_err(JobError::AppError)?;

        // Create Resources
        let resources = Resource::new(cpu, memory)
            .map_err(JobError::ResourceError)?;

        Ok(Self {
            id,
            app,
            name,
            resources,
            status: JobStatus::Starting,
        })
    }
}
