
use std::time::Duration;

pub trait StopRuntimeOsAdapter {
    fn kill(&self, pid: libc::pid_t, signal: libc::c_int) -> libc::c_int;

    fn waitpid(
        &self,
        pid: libc::pid_t,
        status: &mut libc::c_int,
        options: libc::c_int,
    ) -> libc::pid_t;

    fn sleep(&self, duration: Duration);

    fn last_os_error(&self) -> std::io::Error;
}
