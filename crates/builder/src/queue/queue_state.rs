use super::QueuedJob;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueueState {
    pub running: Vec<QueuedJob>,
    pub waiting: Vec<QueuedJob>,
}
