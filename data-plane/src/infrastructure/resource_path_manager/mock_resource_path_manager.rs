
use crate::ports::i_resource_path_manager::IResourcePathManager;

pub struct MockResourcePathManager;

impl IResourcePathManager for MockResourcePathManager {
    fn get_path(&self, job_id: &str) -> String {
        format!("/mock/gt-cloud/{job_id}")
    }
}
