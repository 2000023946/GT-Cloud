#[cfg(all(test, target_os = "linux"))]
use super::process_executor::{LinuxProcessExecutor, ProcessExecutor};

#[cfg(all(test, target_os = "linux"))]
use std::{fs::File, io::ErrorKind};

#[cfg(all(test, target_os = "linux"))]
#[test]
fn execute_returns_error_when_program_does_not_exist() {
    let executor = LinuxProcessExecutor;

    let stdout = File::open("/dev/null").unwrap();
    let stderr = File::open("/dev/null").unwrap();

    let result = executor.execute(
        "/nonexistent/program",
        &[],
        None,
        &[],
        stdout,
        stderr,
    );

    let error = result.unwrap_err();

    assert_eq!(error.kind(), ErrorKind::NotFound);
}