
pub trait IResourcePathManager {
    fn get_path(&self, job_id: &str) -> String;
}
