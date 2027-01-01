use std::{
    cell::RefCell,
    collections::VecDeque,
};

use crate::{
    domain::job::Job,
    ports::runtime::{Runtime, RuntimeError},
};

pub struct MockRuntime {
    pub configure_results: RefCell<VecDeque<Result<(), RuntimeError>>>,
    pub get_pid_results: RefCell<VecDeque<Result<u32, String>>>,
    pub start_results: RefCell<VecDeque<Result<(), RuntimeError>>>,
    pub stop_results: RefCell<VecDeque<Result<(), RuntimeError>>>,
    pub cleanup_results: RefCell<VecDeque<Result<(), String>>>,
    pub get_jobs_results: RefCell<VecDeque<Result<Vec<String>, String>>>,
    pub delete_all_jobs_results: RefCell<VecDeque<Result<(), String>>>,

    pub configure_calls: RefCell<usize>,
    pub get_pid_calls: RefCell<usize>,
    pub start_calls: RefCell<usize>,
    pub stop_calls: RefCell<usize>,
    pub cleanup_calls: RefCell<usize>,
    pub get_jobs_calls: RefCell<usize>,
    pub delete_all_jobs_calls: RefCell<usize>,
}

impl MockRuntime {
    pub fn new() -> Self {
        Self {
            configure_results: RefCell::new(VecDeque::new()),
            get_pid_results: RefCell::new(VecDeque::new()),
            start_results: RefCell::new(VecDeque::new()),
            stop_results: RefCell::new(VecDeque::new()),
            cleanup_results: RefCell::new(VecDeque::new()),
            get_jobs_results: RefCell::new(VecDeque::new()),
            delete_all_jobs_results: RefCell::new(VecDeque::new()),

            configure_calls: RefCell::new(0),
            get_pid_calls: RefCell::new(0),
            start_calls: RefCell::new(0),
            stop_calls: RefCell::new(0),
            cleanup_calls: RefCell::new(0),
            get_jobs_calls: RefCell::new(0),
            delete_all_jobs_calls: RefCell::new(0),
        }
    }

    pub fn set_configure_results(&self, results: Vec<Result<(), RuntimeError>>) {
        *self.configure_results.borrow_mut() = results.into();
    }

    pub fn set_get_pid_results(&self, results: Vec<Result<u32, String>>) {
        *self.get_pid_results.borrow_mut() = results.into();
    }

    pub fn set_start_results(&self, results: Vec<Result<(), RuntimeError>>) {
        *self.start_results.borrow_mut() = results.into();
    }

    pub fn set_stop_results(&self, results: Vec<Result<(), RuntimeError>>) {
        *self.stop_results.borrow_mut() = results.into();
    }

    pub fn set_cleanup_results(&self, results: Vec<Result<(), String>>) {
        *self.cleanup_results.borrow_mut() = results.into();
    }

    pub fn set_get_jobs_results(&self, results: Vec<Result<Vec<String>, String>>) {
        *self.get_jobs_results.borrow_mut() = results.into();
    }

    pub fn set_delete_all_jobs_results(&self, results: Vec<Result<(), String>>) {
        *self.delete_all_jobs_results.borrow_mut() = results.into();
    }
}

impl Default for MockRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl Runtime for MockRuntime {
    fn configure(&self, _job: &Job) -> Result<(), RuntimeError> {
        *self.configure_calls.borrow_mut() += 1;

        self.configure_results
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(()))
    }

    fn get_pid(&self, _job: &Job) -> Result<u32, String> {
        *self.get_pid_calls.borrow_mut() += 1;

        self.get_pid_results
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(1234))
    }

    fn start(&self, _job: &Job) -> Result<(), RuntimeError> {
        *self.start_calls.borrow_mut() += 1;

        self.start_results
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(()))
    }

    fn stop(&self, _job_id: String) -> Result<(), RuntimeError> {
        *self.stop_calls.borrow_mut() += 1;

        self.stop_results
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(()))
    }

    fn cleanup(&self, _job_id: String) -> Result<(), String> {
        *self.cleanup_calls.borrow_mut() += 1;

        self.cleanup_results
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(()))
    }

    fn get_jobs(&self) -> Result<Vec<String>, String> {
        *self.get_jobs_calls.borrow_mut() += 1;

        self.get_jobs_results
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(Vec::new()))
    }

    fn delete_all_jobs(&self) -> Result<(), String> {
        *self.delete_all_jobs_calls.borrow_mut() += 1;

        self.delete_all_jobs_results
            .borrow_mut()
            .pop_front()
            .unwrap_or(Ok(()))
    }
}