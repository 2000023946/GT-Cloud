
use serde::{Deserialize, Serialize};

use crate::{
    infrastructure::runtime::states::runtime_state::RuntimeState,
    ports::i_stop_runtime_os_adapter::StopRuntimeOsAdapter,
};

#[derive(Debug, Serialize, Deserialize)]
pub enum StopRuntimeError {
    ProcessNotFound(String),
    ProcessIdNotFound(String),
    InvalidProcessId(String),

    SignalPermissionDenied {
        pid: i32,
    },
    SignalFailed {
        pid: i32,
        error: String,
    },
    WaitFailed {
        pid: i32,
        error: String,
    },
    ProcessTerminationTimedOut {
        pid: i32,
    },
}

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
    ) -> Result<(), StopRuntimeError> {
        let pid = self.resolve_process_id(state, &job_id)?;

        // Request graceful termination.
        if self.send_signal(pid, libc::SIGTERM)? {
            return Ok(());
        }

        // Wait for graceful termination.
        if self.wait_for_process_termination(pid, 2)? {
            return Ok(());
        }

        // Force termination if the process is still running.
        if self.send_signal(pid, libc::SIGKILL)? {
            return Ok(());
        }

        // Confirm termination after SIGKILL.
        self.confirm_process_termination(pid, 2)?;

        Ok(())
    }

    pub fn resolve_process_id(
        &self,
        state: &RuntimeState,
        job_id: &str,
    ) -> Result<libc::pid_t, StopRuntimeError> {
        let process = state
            .get_process(job_id)
            .ok_or_else(|| {
                StopRuntimeError::ProcessNotFound(job_id.to_string())
            })?;

        let pid = process
            .pid
            .ok_or_else(|| {
                StopRuntimeError::ProcessIdNotFound(job_id.to_string())
            })?;

        libc::pid_t::try_from(pid)
            .map_err(|_| StopRuntimeError::InvalidProcessId(job_id.to_string()))
    }

    /// Returns true if the process no longer exists.
    /// Returns false if the signal was sent successfully.
    pub fn send_signal(
        &self,
        pid: libc::pid_t,
        signal: libc::c_int,
    ) -> Result<bool, StopRuntimeError> {
        let result = self.os_adapter.kill(pid, signal);

        if result != -1 {
            return Ok(false);
        }

        let error = self.os_adapter.last_os_error();

        match error.raw_os_error() {
            Some(libc::ESRCH) => Ok(true),

            Some(libc::EPERM) => {
                Err(StopRuntimeError::SignalPermissionDenied {
                    pid,
                })
            }

            _ => Err(StopRuntimeError::SignalFailed {
                pid,
                error: error.to_string(),
            }),
        }
    }

    /// Waits until the process exits or the timeout expires.
    pub fn wait_for_process_termination(
        &self,
        pid: libc::pid_t,
        timeout_secs: u64,
    ) -> Result<bool, StopRuntimeError> {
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

                return Err(StopRuntimeError::WaitFailed {
                    pid,
                    error: error.to_string(),
                });
            }

            self.os_adapter
                .sleep(std::time::Duration::from_millis(100));
        }

        Ok(false)
    }

    /// Confirms termination after SIGKILL.
    pub fn confirm_process_termination(
        &self,
        pid: libc::pid_t,
        timeout_secs: u64,
    ) -> Result<(), StopRuntimeError> {
        match self.wait_for_process_termination(pid, timeout_secs)? {
            true => Ok(()),
            false => Err(
                StopRuntimeError::ProcessTerminationTimedOut { pid },
            ),
        }
    }
}
