
use crate::{domain::globals::globals::GT_CLOUD_CGROUP, ports::i_resource_path_manager::IResourcePathManager};

/// Generates deterministic locations for job-specific resource controls.
pub struct ResourcePathManager {
    pub(crate) root: String,
}

impl ResourcePathManager {
    pub fn new() -> Self {
        Self { root: GT_CLOUD_CGROUP.to_string() }
    }
}

impl IResourcePathManager for ResourcePathManager {
    fn get_path(&self, job_id: &str) -> String {
        let root = self.root.trim_end_matches('/');

        if root.is_empty() {
            format!("/{job_id}")
        } else {
            format!("{root}/{job_id}")
        }
    }
}
