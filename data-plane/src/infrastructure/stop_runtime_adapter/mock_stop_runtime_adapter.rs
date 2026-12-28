
use std::{
    cell::RefCell,
    collections::VecDeque,
    io,
    time::Duration,
};

use crate::ports::i_stop_runtime_os_adapter::StopRuntimeOsAdapter;

pub struct MockStopRuntimeOsAdapter {
    pub kill_results: RefCell<VecDeque<Result<(), i32>>>,
    pub waitpid_results: RefCell<VecDeque<Result<libc::pid_t, i32>>>,
    pub errors: RefCell<VecDeque<i32>>,
    pub signals_sent: RefCell<Vec<(libc::pid_t, libc::c_int)>>,
    pub waitpid_calls: RefCell<usize>,
    pub sleep_calls: RefCell<usize>,
}

impl MockStopRuntimeOsAdapter {
    pub fn new() -> Self {
        Self {
            kill_results: RefCell::new(VecDeque::new()),
            waitpid_results: RefCell::new(VecDeque::new()),
            errors: RefCell::new(VecDeque::new()),
            signals_sent: RefCell::new(Vec::new()),
            waitpid_calls: RefCell::new(0),
            sleep_calls: RefCell::new(0),
        }
    }

    pub fn set_kill_results(&self, results: Vec<Result<(), i32>>) {
        *self.kill_results.borrow_mut() = results.into();
    }

    pub fn set_waitpid_results(
        &self,
        results: Vec<Result<libc::pid_t, i32>>,
    ) {
        *self.waitpid_results.borrow_mut() = results.into();
    }

    pub fn set_errors(&self, errors: Vec<i32>) {
        *self.errors.borrow_mut() = errors.into();
    }
}

impl StopRuntimeOsAdapter for MockStopRuntimeOsAdapter {
    fn kill(
        &self,
        pid: libc::pid_t,
        signal: libc::c_int,
    ) -> libc::c_int {
        self.signals_sent.borrow_mut().push((pid, signal));

        match self.kill_results.borrow_mut().pop_front().unwrap_or(Ok(())) {
            Ok(()) => 0,
            Err(_) => -1,
        }
    }

    fn waitpid(
        &self,
        _pid: libc::pid_t,
        _status: &mut libc::c_int,
        _options: libc::c_int,
    ) -> libc::pid_t {
        *self.waitpid_calls.borrow_mut() += 1;

        match self.waitpid_results.borrow_mut().pop_front().unwrap_or(Ok(0)) {
            Ok(pid) => pid,
            Err(_) => -1,
        }
    }

    fn sleep(&self, _duration: Duration) {
        *self.sleep_calls.borrow_mut() += 1;
    }

    fn last_os_error(&self) -> io::Error {
        let code = self
            .errors
            .borrow_mut()
            .pop_front()
            .unwrap_or(libc::ESRCH);

        io::Error::from_raw_os_error(code)
    }
}
