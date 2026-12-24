pub const MAX_CPU: u32 = 8;
pub const MAX_MEMORY: u32 = 8192;

// Cgroup v2 paths
pub const CGROUP_ROOT: &str = "/sys/fs/cgroup";
pub const INIT_CGROUP: &str = "/sys/fs/cgroup/init";
pub const GT_CLOUD_CGROUP: &str = "/sys/fs/cgroup/gt-cloud";

// Cgroup v2 CPU period in microseconds.
pub const CPU_PERIOD_US: u32 = 100_000;


pub const WORKING_DIRECTORY_ROOT: &str = "/app/GT-Cloud";
pub const STDOUT_LOG_FILE: &str = "stdout.txt";
pub const STDERR_LOG_FILE: &str = "stderr.txt";