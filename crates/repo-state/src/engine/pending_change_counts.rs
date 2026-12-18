#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PendingChangeCounts {
    pub added: usize,
    pub modified: usize,
    pub removed: usize,
}
