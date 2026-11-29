#[cfg(test)]
mod tests {
    use std::{
        collections::VecDeque,
        io,
        sync::Mutex,
        time::Duration,
    };

    use crate::infrastructure::runtime::{
        states::{
            process_state::ProcessState,
            runtime_state::RuntimeState,
        },
        stop_runtime::{
            stop_runtime::StopRuntime,
            stop_runtime_os_adapter::StopRuntimeOsAdapter,
        },
    };

    // ============================================================
    // MOCK OS ADAPTER
    // ============================================================

    struct MockOsAdapter {
        // (return value, errno if return value == -1)
        kill_results: Mutex<VecDeque<(libc::c_int, i32)>>,

        // (return value, errno if return value == -1)
        wait_results: Mutex<VecDeque<(libc::pid_t, i32)>>,

        last_errno: Mutex<i32>,

        kill_calls: Mutex<Vec<(libc::pid_t, libc::c_int)>>,
        wait_calls: Mutex<Vec<(libc::pid_t, libc::c_int)>>,
    }

    impl MockOsAdapter {
        fn new(
            kill_results: Vec<(libc::c_int, i32)>,
            wait_results: Vec<(libc::pid_t, i32)>,
        ) -> Self {
            Self {
                kill_results: Mutex::new(kill_results.into()),
                wait_results: Mutex::new(wait_results.into()),
                last_errno: Mutex::new(0),
                kill_calls: Mutex::new(Vec::new()),
                wait_calls: Mutex::new(Vec::new()),
            }
        }
    }

    impl StopRuntimeOsAdapter for MockOsAdapter {
        fn kill(
            &self,
            pid: libc::pid_t,
            signal: libc::c_int,
        ) -> libc::c_int {
            self.kill_calls
                .lock()
                .unwrap()
                .push((pid, signal));

            let (result, errno) = self
                .kill_results
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or((0, 0));

            if result == -1 {
                *self.last_errno.lock().unwrap() = errno;
            }

            result
        }

        fn waitpid(
            &self,
            pid: libc::pid_t,
            _status: &mut libc::c_int,
            options: libc::c_int,
        ) -> libc::pid_t {
            self.wait_calls
                .lock()
                .unwrap()
                .push((pid, options));

            let (result, errno) = self
                .wait_results
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or((0, 0));

            if result == -1 {
                *self.last_errno.lock().unwrap() = errno;
            }

            result
        }

        fn sleep(&self, duration: Duration) {
            std::thread::sleep(duration);
        }

        fn last_os_error(&self) -> io::Error {
            io::Error::from_raw_os_error(
                *self.last_errno.lock().unwrap(),
            )
        }
    }

    // ============================================================
    // TEST HELPERS
    // ============================================================

    const JOB_ID: &str = "test-job";
    const PID: u32 = 1234;

    fn create_runtime_state(pid: Option<u32>) -> RuntimeState {
        let state = RuntimeState::new();

        state.add_process(
            JOB_ID.to_string(),
            ProcessState {
                program: "sleep".to_string(),
                args: vec!["5".to_string()],
                working_directory: None,
                environment: vec![],
                pid,
            },
        );

        state
    }

    fn create_runtime(
        kill_results: Vec<(libc::c_int, i32)>,
        wait_results: Vec<(libc::pid_t, i32)>,
        pid: Option<u32>,
    ) -> (
        StopRuntime<MockOsAdapter>,
        RuntimeState,
    ) {
        let os_adapter = MockOsAdapter::new(
            kill_results,
            wait_results,
        );

        let state = create_runtime_state(pid);
        let runtime = StopRuntime::new(os_adapter);

        (runtime, state)
    }

    // ============================================================
    // 1. MAIN STOP EXECUTION PATHS
    // ============================================================

    #[test]
    fn stop_returns_success_when_process_already_exited() {
        // SIGTERM returns ESRCH: process already exited.

        let (runtime, state) = create_runtime(
            vec![(-1, libc::ESRCH)],
            vec![],
            Some(PID),
        );

        let result = runtime.stop(&state, JOB_ID.to_string());

        assert!(result.is_ok());

        let kill_calls = runtime.os_adapter.kill_calls.lock().unwrap();

        assert_eq!(kill_calls.len(), 1);
        assert_eq!(kill_calls[0].1, libc::SIGTERM);
    }

    #[test]
    fn stop_returns_success_after_graceful_termination() {
        // SIGTERM succeeds.
        // waitpid confirms process termination.

        let (runtime, state) = create_runtime(
            vec![(0, 0)],
            vec![(PID as libc::pid_t, 0)],
            Some(PID),
        );

        let result = runtime.stop(&state, JOB_ID.to_string());

        assert!(result.is_ok());

        assert_eq!(
            runtime.os_adapter.kill_calls.lock().unwrap().len(),
            1
        );

        assert_eq!(
            runtime.os_adapter.wait_calls.lock().unwrap().len(),
            1
        );
    }

    #[test]
    fn stop_returns_success_after_forced_termination() {
        // SIGTERM succeeds.
        // First wait times out.
        // SIGKILL returns ESRCH: process is already gone.

        let (runtime, state) = create_runtime(
            vec![
                (0, 0),
                (-1, libc::ESRCH),
            ],
            vec![],
            Some(PID),
        );

        let result = runtime.stop(&state, JOB_ID.to_string());

        assert!(result.is_ok());

        let kill_calls = runtime.os_adapter.kill_calls.lock().unwrap();

        assert_eq!(kill_calls.len(), 2);
        assert_eq!(kill_calls[0].1, libc::SIGTERM);
        assert_eq!(kill_calls[1].1, libc::SIGKILL);
    }

    #[test]
    fn stop_returns_success_after_sigkill() {
        let mut wait_results = vec![(0, 0); 20];
        wait_results.push((PID as libc::pid_t, 0));

        let (runtime, state) = create_runtime(
            vec![(0, 0), (0, 0)],
            wait_results,
            Some(PID),
        );

        let result = runtime.stop(&state, JOB_ID.to_string());

        assert!(result.is_ok());

        let kill_calls = runtime.os_adapter.kill_calls.lock().unwrap();

        assert_eq!(kill_calls.len(), 2);
        assert_eq!(kill_calls[0].1, libc::SIGTERM);
        assert_eq!(kill_calls[1].1, libc::SIGKILL);
    }

    #[test]
    fn stop_returns_error_when_process_survives_sigkill() {
        // SIGTERM succeeds.
        // First wait times out.
        // SIGKILL succeeds.
        // Final wait also times out.

        let (runtime, state) = create_runtime(
            vec![
                (0, 0),
                (0, 0),
            ],
            vec![],
            Some(PID),
        );

        let result = runtime.stop(&state, JOB_ID.to_string());

        assert!(result.is_err());
        assert!(
            result.unwrap_err().contains("Failed to terminate process")
        );

        let kill_calls = runtime.os_adapter.kill_calls.lock().unwrap();

        assert_eq!(kill_calls.len(), 2);
        assert_eq!(kill_calls[0].1, libc::SIGTERM);
        assert_eq!(kill_calls[1].1, libc::SIGKILL);
    }

    // ============================================================
    // 2. PROCESS RESOLUTION
    // ============================================================

    #[test]
    fn stop_fails_when_job_does_not_exist() {
        let state = RuntimeState::new();

        let runtime = StopRuntime::new(
            MockOsAdapter::new(vec![], vec![]),
        );

        let result = runtime.stop(&state, JOB_ID.to_string());

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("No process found"));

        assert!(runtime.os_adapter.kill_calls.lock().unwrap().is_empty());
    }

    #[test]
    fn stop_fails_when_process_has_no_pid() {
        let state = create_runtime_state(None);

        let runtime = StopRuntime::new(
            MockOsAdapter::new(vec![], vec![]),
        );

        let result = runtime.stop(&state, JOB_ID.to_string());

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("No PID found"));

        assert!(runtime.os_adapter.kill_calls.lock().unwrap().is_empty());
    }

    #[test]
    fn stop_fails_when_pid_is_invalid() {
        // u32::MAX cannot fit into a signed 32-bit libc::pid_t.

        let state = create_runtime_state(Some(u32::MAX));

        let runtime = StopRuntime::new(
            MockOsAdapter::new(vec![], vec![]),
        );

        let result = runtime.stop(&state, JOB_ID.to_string());

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid PID"));

        assert!(runtime.os_adapter.kill_calls.lock().unwrap().is_empty());
    }

    // ============================================================
    // 3. SIGNAL HANDLING
    // ============================================================

    #[test]
    fn send_signal_returns_false_when_signal_succeeds() {
        let (runtime, _) = create_runtime(
            vec![(0, 0)],
            vec![],
            Some(PID),
        );

        let result = runtime.send_signal(
            PID as libc::pid_t,
            libc::SIGTERM,
        );

        assert_eq!(result.unwrap(), false);
    }

    #[test]
    fn send_signal_returns_true_when_process_does_not_exist() {
        let (runtime, _) = create_runtime(
            vec![(-1, libc::ESRCH)],
            vec![],
            Some(PID),
        );

        let result = runtime.send_signal(
            PID as libc::pid_t,
            libc::SIGTERM,
        );

        assert_eq!(result.unwrap(), true);
    }

    #[test]
    fn send_signal_returns_error_on_permission_denied() {
        let (runtime, _) = create_runtime(
            vec![(-1, libc::EPERM)],
            vec![],
            Some(PID),
        );

        let result = runtime.send_signal(
            PID as libc::pid_t,
            libc::SIGTERM,
        );

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Permission denied"));
    }

    #[test]
    fn send_signal_returns_error_on_other_os_error() {
        let (runtime, _) = create_runtime(
            vec![(-1, libc::EINVAL)],
            vec![],
            Some(PID),
        );

        let result = runtime.send_signal(
            PID as libc::pid_t,
            libc::SIGTERM,
        );

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Failed to signal"));
    }

    // ============================================================
    // 4. WAITING FOR PROCESS TERMINATION
    // ============================================================

    #[test]
    fn wait_returns_true_when_process_terminates() {
        let (runtime, _) = create_runtime(
            vec![],
            vec![(PID as libc::pid_t, 0)],
            Some(PID),
        );

        let result = runtime.wait_for_process_termination(
            PID as libc::pid_t,
            1,
        );

        assert_eq!(result.unwrap(), true);
    }

    #[test]
    fn wait_returns_false_when_timeout_expires() {
        let (runtime, _) = create_runtime(
            vec![],
            vec![],
            Some(PID),
        );

        let result = runtime.wait_for_process_termination(
            PID as libc::pid_t,
            0,
        );

        assert_eq!(result.unwrap(), false);

        assert!(
            runtime.os_adapter.wait_calls.lock().unwrap().is_empty()
        );
    }

    #[test]
    fn wait_retries_when_interrupted() {
        let (runtime, _) = create_runtime(
            vec![],
            vec![
                (-1, libc::EINTR),
                (PID as libc::pid_t, 0),
            ],
            Some(PID),
        );

        let result = runtime.wait_for_process_termination(
            PID as libc::pid_t,
            1,
        );

        assert_eq!(result.unwrap(), true);

        assert_eq!(
            runtime.os_adapter.wait_calls.lock().unwrap().len(),
            2
        );
    }

    #[test]
    fn wait_returns_error_on_other_waitpid_error() {
        let (runtime, _) = create_runtime(
            vec![],
            vec![(-1, libc::ECHILD)],
            Some(PID),
        );

        let result = runtime.wait_for_process_termination(
            PID as libc::pid_t,
            1,
        );

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Failed to wait"));
    }
}