
#[cfg(test)]
mod tests {
    use crate::domain::{globals::globals::{MAX_CPU, MAX_MEMORY}, resource::{Resource, resource::ResourceError}};

use super::*;

    #[test]
    fn test_new_resource() {
        let resource = Resource::new(2.0, 512.0)
            .expect("Resource creation should succeed");

        assert_eq!(resource.cpu, 2.0);
        assert_eq!(resource.memory, 512.0);
    }

    #[test]
    fn test_new_resource_with_different_values() {
        let resource = Resource::new(4.0, 1024.0)
            .expect("Resource creation should succeed");

        assert_eq!(resource.cpu, 4.0);
        assert_eq!(resource.memory, 1024.0);
    }

    #[test]
    fn test_cpu_too_small() {
        let result = Resource::new(0.0, 512.0);

        assert!(matches!(
            result,
            Err(ResourceError::CpuTooSmall)
        ));
    }

    #[test]
    fn test_cpu_too_large() {
        let result = Resource::new(MAX_CPU as f32, 512.0);

        assert!(matches!(
            result,
            Err(ResourceError::CpuTooLarge)
        ));
    }

    #[test]
    fn test_memory_too_small() {
        let result = Resource::new(2.0, 0.0);

        assert!(matches!(
            result,
            Err(ResourceError::MemoryTooSmall)
        ));
    }

    #[test]
    fn test_memory_too_large() {
        let result = Resource::new(2.0, MAX_MEMORY as f32);

        assert!(matches!(
            result,
            Err(ResourceError::MemoryTooLarge)
        ));
    }
}
