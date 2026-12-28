
use super::*;
use crate::{infrastructure::stop_runtime_adapter::mock_stop_runtime_adapter::MockStopRuntimeOsAdapter, ports::i_stop_runtime_os_adapter::StopRuntimeOsAdapter};
use std::time::Duration;

#[test]
fn kill_records_signal_and_returns_configured_result() {
    let adapter = MockStopRuntimeOsAdapter::new();

    let result = adapter.kill(1234, libc::SIGTERM);

    assert_eq!(result, 0);
    assert_eq!(
        *adapter.signals_sent.borrow(),
        vec![(1234, libc::SIGTERM)]
    );
}

#[test]
fn waitpid_returns_configured_result_and_tracks_call() {
    let adapter = MockStopRuntimeOsAdapter::new();
    adapter.set_waitpid_results(vec![Ok(1234)]);

    let mut status = 0;
    let result = adapter.waitpid(1234, &mut status, libc::WNOHANG);

    assert_eq!(result, 1234);
    assert_eq!(*adapter.waitpid_calls.borrow(), 1);
}

#[test]
fn sleep_tracks_call() {
    let adapter = MockStopRuntimeOsAdapter::new();

    adapter.sleep(Duration::from_millis(10));

    assert_eq!(*adapter.sleep_calls.borrow(), 1);
}

#[test]
fn last_os_error_returns_configured_error() {
    let adapter = MockStopRuntimeOsAdapter::new();
    adapter.set_kill_results(vec![Err(libc::EPERM)]);
    adapter.set_errors(vec![libc::EPERM]);

    let error = adapter.last_os_error();

    assert_eq!(error.raw_os_error(), Some(libc::EPERM));
}
