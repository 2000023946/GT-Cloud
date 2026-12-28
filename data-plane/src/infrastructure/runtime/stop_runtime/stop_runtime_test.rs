
#[cfg(test)]
mod tests {
    use super::*;

    use crate::infrastructure::{runtime::{
        states::{
            process_state::ProcessState,
            runtime_state::RuntimeState,
        }, stop_runtime::stop_runtime::{StopRuntime, StopRuntimeError},
    }, stop_runtime_adapter::mock_stop_runtime_adapter::MockStopRuntimeOsAdapter};

    fn create_state(pid: Option<u32>) -> RuntimeState {
        let state = RuntimeState::new();

        state.add_process(
            "job-1".to_string(),
            ProcessState {
                program: "test".to_string(),
                args: vec![],
                working_directory: None,
                environment: vec![],
                pid,
            },
        );

        state
    }

    fn create_runtime() -> StopRuntime<MockStopRuntimeOsAdapter> {
        StopRuntime::new(MockStopRuntimeOsAdapter::new())
    }

    #[test]
    fn resolve_process_id_succeeds() {
        let runtime = create_runtime();
        let state = create_state(Some(1234));

        let result = runtime.resolve_process_id(&state, "job-1");

        assert_eq!(result.unwrap(), 1234);
    }

    #[test]
    fn resolve_process_id_fails_when_process_not_found() {
        let runtime = create_runtime();
        let state = RuntimeState::new();

        let result = runtime.resolve_process_id(&state, "job-1");

        assert!(matches!(
            result,
            Err(StopRuntimeError::ProcessNotFound(job_id))
                if job_id == "job-1"
        ));
    }

    #[test]
    fn resolve_process_id_fails_when_pid_not_found() {
        let runtime = create_runtime();
        let state = create_state(None);

        let result = runtime.resolve_process_id(&state, "job-1");

        assert!(matches!(
            result,
            Err(StopRuntimeError::ProcessIdNotFound(job_id))
                if job_id == "job-1"
        ));
    }

    #[test]
    fn send_signal_succeeds() {
        let runtime = create_runtime();

        let result = runtime.send_signal(1234, libc::SIGTERM);

        assert_eq!(result.unwrap(), false);
    }

    #[test]
    fn send_signal_returns_true_when_process_does_not_exist() {
        let adapter = MockStopRuntimeOsAdapter::new();
        adapter.set_kill_results(vec![Err(libc::ESRCH)]);
        adapter.set_errors(vec![libc::ESRCH]);

        let runtime = StopRuntime::new(adapter);

        let result = runtime.send_signal(1234, libc::SIGTERM);

        assert_eq!(result.unwrap(), true);
    }

    #[test]
    fn send_signal_fails_when_permission_is_denied() {
        let adapter = MockStopRuntimeOsAdapter::new();
        adapter.set_kill_results(vec![Err(libc::EPERM)]);
        adapter.set_errors(vec![libc::EPERM]);

        let runtime = StopRuntime::new(adapter);

        let result = runtime.send_signal(1234, libc::SIGTERM);

        assert!(matches!(
            result,
            Err(StopRuntimeError::SignalPermissionDenied { pid })
                if pid == 1234
        ));
    }

    #[test]
    fn send_signal_fails_with_unexpected_os_error() {
        let adapter = MockStopRuntimeOsAdapter::new();
        adapter.set_kill_results(vec![Err(libc::EINVAL)]);
        adapter.set_errors(vec![libc::EINVAL]);

        let runtime = StopRuntime::new(adapter);

        let result = runtime.send_signal(1234, libc::SIGTERM);

        assert!(matches!(
            result,
            Err(StopRuntimeError::SignalFailed { pid, error })
                if pid == 1234 && !error.is_empty()
        ));
    }

    #[test]
    fn wait_for_process_termination_succeeds() {
        let adapter = MockStopRuntimeOsAdapter::new();
        adapter.set_waitpid_results(vec![Ok(1234)]);

        let runtime = StopRuntime::new(adapter);

        let result = runtime.wait_for_process_termination(1234, 2);

        assert_eq!(result.unwrap(), true);
    }

    #[test]
    fn wait_for_process_termination_returns_false_when_timeout_expires() {
        let runtime = create_runtime();

        let result = runtime.wait_for_process_termination(1234, 0);

        assert_eq!(result.unwrap(), false);
    }

    #[test]
    fn wait_for_process_termination_handles_interrupted_wait() {
        let adapter = MockStopRuntimeOsAdapter::new();
        adapter.set_waitpid_results(vec![
            Err(libc::EINTR),
            Ok(1234),
        ]);
        adapter.set_errors(vec![libc::EINTR]);

        let runtime = StopRuntime::new(adapter);

        let result = runtime.wait_for_process_termination(1234, 2);

        assert_eq!(result.unwrap(), true);
    }

    #[test]
    fn wait_for_process_termination_fails_with_unexpected_os_error() {
        let adapter = MockStopRuntimeOsAdapter::new();
        adapter.set_waitpid_results(vec![Err(libc::ECHILD)]);
        adapter.set_errors(vec![libc::ECHILD]);

        let runtime = StopRuntime::new(adapter);

        let result = runtime.wait_for_process_termination(1234, 2);

        assert!(matches!(
            result,
            Err(StopRuntimeError::WaitFailed { pid, error })
                if pid == 1234 && !error.is_empty()
        ));
    }

    #[test]
    fn confirm_process_termination_succeeds() {
        let adapter = MockStopRuntimeOsAdapter::new();
        adapter.set_waitpid_results(vec![Ok(1234)]);

        let runtime = StopRuntime::new(adapter);

        let result = runtime.confirm_process_termination(1234, 2);

        assert!(result.is_ok());
    }

    #[test]
    fn confirm_process_termination_fails_when_timeout_expires() {
        let runtime = create_runtime();

        let result = runtime.confirm_process_termination(1234, 0);

        assert!(matches!(
            result,
            Err(StopRuntimeError::ProcessTerminationTimedOut { pid })
                if pid == 1234
        ));
    }

    #[test]
    fn stop_fails_when_process_does_not_exist() {
        let runtime = create_runtime();
        let state = RuntimeState::new();

        let result = runtime.stop(&state, "job-1".to_string());

        assert!(matches!(
            result,
            Err(StopRuntimeError::ProcessNotFound(job_id))
                if job_id == "job-1"
        ));
    }

    #[test]
    fn stop_fails_when_process_has_no_pid() {
        let runtime = create_runtime();
        let state = create_state(None);

        let result = runtime.stop(&state, "job-1".to_string());

        assert!(matches!(
            result,
            Err(StopRuntimeError::ProcessIdNotFound(job_id))
                if job_id == "job-1"
        ));
    }

    #[test]
    fn stop_succeeds_when_process_terminates_after_sigterm() {
        let adapter = MockStopRuntimeOsAdapter::new();
        adapter.set_kill_results(vec![Ok(())]);
        adapter.set_waitpid_results(vec![Ok(1234)]);

        let runtime = StopRuntime::new(adapter);
        let state = create_state(Some(1234));

        let result = runtime.stop(&state, "job-1".to_string());

        assert!(result.is_ok());
    }

    #[test]
    fn stop_succeeds_when_process_is_already_gone() {
        let adapter = MockStopRuntimeOsAdapter::new();
        adapter.set_kill_results(vec![Err(libc::ESRCH)]);
        adapter.set_errors(vec![libc::ESRCH]);

        let runtime = StopRuntime::new(adapter);
        let state = create_state(Some(1234));

        let result = runtime.stop(&state, "job-1".to_string());

        assert!(result.is_ok());
    }
}
