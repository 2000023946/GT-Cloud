#[derive(Clone, Debug)]
pub enum JobStatus {
    Received,
    Starting,
    Running,
    Completed,
    Failed,
    Stopped,
}