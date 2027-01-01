use std::{
    cell::RefCell,
    collections::VecDeque,
};

use crate::{
    domain::job::Job,
    ports::resource_manager::{ResourceManager, ResourceManagerError},
};

pub struct MockResourceManager {
    pub configure_results: RefCell<VecDeque<Result<(), ResourceManagerError>>>,
    pub start_results: RefCell<VecDeque<Result<(), ResourceManagerError>>>,
    pub stop_results: RefCell<VecDeque<Result<(), ResourceManagerError>>>,
    pub delete_all_jobs_results: RefCell<VecDeque<Result<(), ResourceManagerError>>>,

    pub configure_calls: RefCell<usize>,
    pub start_calls: RefCell<usize>,
    pub stop_calls: RefCell<usize>,
    pub delete_all_jobs_calls: RefCell<usize>,
}

impl MockResourceManager {
    pub fn new() -> Self {
        Self {
            configure_results: RefCell::new(VecDeque::new()),
            start_results: RefCell::new(VecDeque::new()),
            stop_results: RefCell::new(VecDeque::new()),
            delete_all_jobs_results: RefCell::new(VecDeque::new()),

            configure_calls: RefCell::new(0),
            start_calls: RefCell::new(0),
            stop_calls: RefCell::new(0),
            delete_all_jobs_calls: RefCell::new(0),
        }
    }

    pub fn set_configure_results(
        &self,
        results: Vec<Result<(), ResourceManagerError>>,
    ) {
        *self.configure_results.borrow_mut() = results.into();
    }

    pub fn set_start_results(
        &self,
        results: Vec<Result<(), ResourceManagerError>>,
    ) {
        *self.start_results.borrow_mut() = results.into();
    }

    pub fn set_stop_results(
        &self,
        results: Vec<Result<(), ResourceManagerError>>,
    ) {
        *self.stop_results.borrow_mut() = results.into();
    }

    pub fn set_delete_all_jobs_results(
        &self,
        results: Vec<Result<(), ResourceManagerError>>,
    ) {
        *self.delete_all_jobs_results.borrow_mut() = results.into();
    }
}

impl Default for MockResourceManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ResourceManager for MockResourceManager {
    fn configure(&self, _job: &Job) -> Result<(), ResourceManagerError> {
        *self.configure_calls.borrow_mut() += 1;

        self.configure_results
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(()))
    }

    fn start(
        &self,
        _job: &Job,
        _pid: u32,
    ) -> Result<(), ResourceManagerError> {
        *self.start_calls.borrow_mut() += 1;

        self.start_results
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(()))
    }

    fn stop(&self, _job_id: String) -> Result<(), ResourceManagerError> {
        *self.stop_calls.borrow_mut() += 1;

        self.stop_results
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(()))
    }

    fn delete_all_jobs(&self) -> Result<(), ResourceManagerError> {
        *self.delete_all_jobs_calls.borrow_mut() += 1;

        self.delete_all_jobs_results
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(()))
    }
}