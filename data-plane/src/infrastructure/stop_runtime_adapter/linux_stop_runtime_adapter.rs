
use crate::ports::i_stop_runtime_os_adapter::StopRuntimeOsAdapter;

pub struct LinuxStopRuntimeOsAdapter;

impl LinuxStopRuntimeOsAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl StopRuntimeOsAdapter for LinuxStopRuntimeOsAdapter {
    fn kill(
        &self,
        pid: libc::pid_t,
        signal: libc::c_int,
    ) -> libc::c_int {
        unsafe { libc::kill(pid, signal) }
    }

    fn last_os_error(&self) -> std::io::Error {
        std::io::Error::last_os_error()
    }

    fn waitpid(
        &self,
        pid: libc::pid_t,
        status: &mut libc::c_int,
        options: libc::c_int,
    ) -> libc::pid_t {
        unsafe { libc::waitpid(pid, status, options) }
    }

    fn sleep(&self, duration: std::time::Duration) {
        std::thread::sleep(duration);
    }
}
