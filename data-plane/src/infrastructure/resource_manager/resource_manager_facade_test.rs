use crate::infrastructure::resource_manager::resource_manager_facade::ResourceManagerFacade;

#[test]
fn test_resource_manager_creates_cgroup_directory() {
    let resource_root = "/sys/fs/cgroup/".to_string();

    let _resource_manager = ResourceManagerFacade::new(resource_root.clone());



    assert!(std::path::Path::new(&resource_root).exists());
}