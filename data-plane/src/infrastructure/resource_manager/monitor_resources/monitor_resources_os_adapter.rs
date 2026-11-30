/// OS-level reads for a process's resource usage.
///
/// Abstracted so unit tests can inject a mock without spawning real processes.
pub trait ResourceMonitorOsAdapter {
    /// Returns current RSS memory in bytes for the given PID.
    fn read_memory_bytes(&self, pid: u32) -> Result<u64, String>;

    /// Returns CPU usage as a fraction in [0.0, 1.0] for the given PID.
    fn read_cpu_usage(&self, pid: u32) -> Result<f32, String>;
}

/// Production implementation: reads /proc/{pid}/status and /proc/{pid}/stat.
pub struct LinuxResourceMonitorOsAdapter;

impl ResourceMonitorOsAdapter for LinuxResourceMonitorOsAdapter {
    fn read_memory_bytes(&self, pid: u32) -> Result<u64, String> {
        let path = format!("/proc/{}/status", pid);
        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read {}: {}", path, e))?;

        for line in content.lines() {
            if line.starts_with("VmRSS:") {
                // Format: "VmRSS:   1234 kB"
                let kb: u64 = line
                    .split_whitespace()
                    .nth(1)
                    .ok_or_else(|| format!("Malformed VmRSS line: {}", line))?
                    .parse()
                    .map_err(|e| format!("Failed to parse VmRSS: {}", e))?;
                return Ok(kb * 1024);
            }
        }

        Err(format!("VmRSS not found in {}", path))
    }

    fn read_cpu_usage(&self, pid: u32) -> Result<f32, String> {
        // Read utime + stime from /proc/{pid}/stat (fields 14 and 15, 1-indexed).
        let path = format!("/proc/{}/stat", pid);
        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read {}: {}", path, e))?;

        let fields: Vec<&str> = content.split_whitespace().collect();
        if fields.len() < 15 {
            return Err(format!("Unexpected /proc/stat format for pid {}", pid));
        }

        let utime: u64 = fields[13]
            .parse()
            .map_err(|e| format!("Failed to parse utime: {}", e))?;
        let stime: u64 = fields[14]
            .parse()
            .map_err(|e| format!("Failed to parse stime: {}", e))?;

        // Total ticks consumed by the process. We express usage as a ratio of
        // process ticks to total system ticks since boot — a lightweight proxy
        // that avoids a two-sample delta. Within_limits comparison uses the
        // configured CPU core count as the ceiling.
        let ticks_per_sec = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;
        let uptime_secs = read_uptime()?;
        let total_time_secs = (utime + stime) as f64 / ticks_per_sec;

        if uptime_secs <= 0.0 {
            return Err("System uptime is zero — cannot compute CPU usage".to_string());
        }

        Ok((total_time_secs / uptime_secs) as f32)
    }
}

fn read_uptime() -> Result<f64, String> {
    let content = std::fs::read_to_string("/proc/uptime")
        .map_err(|e| format!("Failed to read /proc/uptime: {}", e))?;
    content
        .split_whitespace()
        .next()
        .ok_or_else(|| "/proc/uptime is empty".to_string())?
        .parse::<f64>()
        .map_err(|e| format!("Failed to parse uptime: {}", e))
}
