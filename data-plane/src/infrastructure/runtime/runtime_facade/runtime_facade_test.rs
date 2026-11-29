#[cfg(test)]
mod tests {

    use crate::{
        domain::{
            app::App,
            job::{Job, JobStatus},
            resource::Resource,
        }, infrastructure::runtime::runtime_facade::runtime_facade::{RuntimeFacade}, ports::runtime::Runtime,
    };

    fn create_test_job() -> Job {
        Job {
            id: "integration-test-001".to_string(),
            name: "Integration Test".to_string(),

            app: App {
                id: "test-app".to_string(),
                code_path: String::new(),
                command: "sleep 30".to_string(),
                environment: vec![],
            },

            status: JobStatus::Received,

            resources: Resource {
                cpu: 1.0,
                memory: (128 * 1024 * 1024) as f32,
            },

        }
    }

    #[test]
    fn test_complete_runtime_lifecycle() {
        let facade = RuntimeFacade::new();

        let job = create_test_job();

        // 1. Configure
        facade
            .configure(&job)
            .expect("Configuration failed");

        println!("Job configured");

        // 2. Start
        facade
            .start(&job)
            .expect("Starting job failed");

        println!("Job started");



        // 4. Stop
        facade
            .stop(job.id.clone())
            .expect("Stopping job failed");

        println!("Job stopped");

        // 5. Cleanup
        facade
            .cleanup(job.id.clone())
            .expect("Cleanup failed");

        println!("Job cleaned up");
    }
}