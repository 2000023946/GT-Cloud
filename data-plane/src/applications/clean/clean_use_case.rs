use std::sync::Arc;

use crate::ports::{
    i_code_repository::ICodeRepository,
    resource_manager::ResourceManager,
    runtime::Runtime,
};

pub struct CleanUseCase<C, R, T>
where
    C: ICodeRepository,
    R: ResourceManager,
    T: Runtime,
{
    pub code_repository: Arc<C>,
    pub resource_manager: Arc<R>,
    pub runtime: Arc<T>,
}

impl<C, R, T> CleanUseCase<C, R, T>
where
    C: ICodeRepository,
    R: ResourceManager,
    T: Runtime,
{
    pub fn new(
        code_repository: Arc<C>,
        resource_manager: Arc<R>,
        runtime: Arc<T>,
    ) -> Self {
        Self {
            code_repository,
            resource_manager,
            runtime,
        }
    }

    pub fn execute(&self) -> Result<(), String> {
        let _ = self.runtime.delete_all_jobs();
        let _ = self.resource_manager.delete_all_jobs();
        let _ = self.code_repository.delete_all();

        Ok(())
    }
}