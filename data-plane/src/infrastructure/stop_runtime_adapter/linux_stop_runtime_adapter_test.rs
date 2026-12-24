
use super::*;
use crate::infrastructure::stop_runtime_adapter::linux_stop_runtime_adapter::LinuxStopRuntimeOsAdapter;
use crate::ports::i_stop_runtime_os_adapter::StopRuntimeOsAdapter;
use std::process::Command;
use std::time::Duration;

#[test]
fn kill_terminates_child_process() {
    let adapter = LinuxStopRuntimeOsAdapter::new();

    let child = Command::new("sleep")
        .arg("10")
        .spawn()
        .expect("Failed to spawn child process");

    let pid = child.id() as libc::pid_t;

    let result = adapter.kill(pid, libc::SIGKILL);

    assert_eq!(result, 0);

    let mut status = 0;
    let wait_result = adapter.waitpid(pid, &mut status, 0);

    assert_eq!(wait_result, pid);
}

#[test]
fn waitpid_returns_child_process_id() {
    let adapter = LinuxStopRuntimeOsAdapter::new();

    let child = Command::new("true")
        .spawn()
        .expect("Failed to spawn child process");

    let pid = child.id() as libc::pid_t;

    let mut status = 0;
    let result = adapter.waitpid(pid, &mut status, 0);

    assert_eq!(result, pid);
}

#[test]
fn sleep_waits_for_duration() {
    let adapter = LinuxStopRuntimeOsAdapter::new();

    adapter.sleep(Duration::from_millis(10));
}

#[test]
fn last_os_error_returns_system_error() {
    let adapter = LinuxStopRuntimeOsAdapter::new();

    let result = adapter.kill(-999999, libc::SIGTERM);

    assert_eq!(result, -1);

    let error = adapter.last_os_error();

    assert_eq!(error.raw_os_error(), Some(libc::ESRCH));
}
