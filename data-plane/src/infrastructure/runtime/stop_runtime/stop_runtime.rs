use crate::{
    infrastructure::runtime::{
        states::runtime_state::RuntimeState,
        stop_runtime::stop_runtime_os_adapter::StopRuntimeOsAdapter,
    },
};

pub struct StopRuntime<A: StopRuntimeOsAdapter> {
    pub(crate) os_adapter: A,
}

impl<A: StopRuntimeOsAdapter> StopRuntime<A> {
    pub fn new(os_adapter: A) -> Self {
        Self { os_adapter }
    }

    pub fn stop(
        &self,
        state: &RuntimeState,
        job_id: String,
    ) -> Result<(), String> {
        let pid = self.resolve_process_id(state, &job_id)?;

        // Request graceful termination.
        if self.send_signal(pid, libc::SIGTERM)? {
            return Ok(());
        }

        // Wait for graceful termination before forcing the process to stop.
        if self.wait_for_process_termination(pid, 2)? {
            return Ok(());
        }

        // Force termination if the process is still running.
        if self.send_signal(pid, libc::SIGKILL)? {
            return Ok(());
        }

        // Fail if the process remains alive after SIGKILL.
        self.confirm_process_termination(pid, 2)?;

        Ok(())
    }

    fn resolve_process_id(
        &self,
        state: &RuntimeState,
        job_id: &str,
    ) -> Result<libc::pid_t, String> {
        let process = state
            .get_process(job_id)
            .ok_or_else(|| format!("No process found for job {}", job_id))?;

        let pid = process
            .pid
            .ok_or_else(|| format!("No PID found for job {}", job_id))?;

        libc::pid_t::try_from(pid)
            .map_err(|_| format!("Invalid PID for job {}", job_id))
    }

    /// Sends a signal to the process.
    ///
    /// Returns:
    /// - Ok(true) if the process no longer exists.
    /// - Ok(false) if the signal was sent successfully.
    /// - Err(error) if signaling failed.
    pub fn send_signal(
        &self,
        pid: libc::pid_t,
        signal: libc::c_int,
    ) -> Result<bool, String> {
        let result = self.os_adapter.kill(pid, signal);

        if result != -1 {
            return Ok(false);
        }

        let error = self.os_adapter.last_os_error();

        match error.raw_os_error() {
            Some(libc::ESRCH) => Ok(true),

            Some(libc::EPERM) => Err(format!(
                "Permission denied when signaling process {}",
                pid
            )),

            _ => Err(format!(
                "Failed to signal process {}: {}",
                pid, error
            )),
        }
    }

    /// Waits until the process exits or the timeout expires.
    pub fn wait_for_process_termination(
        &self,
        pid: libc::pid_t,
        timeout_secs: u64,
    ) -> Result<bool, String> {
        let start_time = std::time::Instant::now();
        let timeout = std::time::Duration::from_secs(timeout_secs);

        while start_time.elapsed() < timeout {
            let mut status: libc::c_int = 0;

            let result = self
                .os_adapter
                .waitpid(pid, &mut status, libc::WNOHANG);

            if result == pid {
                return Ok(true);
            }

            if result == -1 {
                let error = self.os_adapter.last_os_error();

                if error.raw_os_error() == Some(libc::EINTR) {
                    continue;
                }

                return Err(format!(
                    "Failed to wait for process {}: {}",
                    pid, error
                ));
            }

            self.os_adapter
                .sleep(std::time::Duration::from_millis(100));
        }

        Ok(false)
    }

    /// Waits for termination after SIGKILL and reports failure on timeout.
    pub fn confirm_process_termination(
        &self,
        pid: libc::pid_t,
        timeout_secs: u64,
    ) -> Result<(), String> {
        match self.wait_for_process_termination(pid, timeout_secs) {
            Ok(true) => Ok(()),
            Ok(false) => Err(format!(
                "Failed to terminate process with PID {}",
                pid
            )),
            Err(error) => Err(error),
        }
    }
}