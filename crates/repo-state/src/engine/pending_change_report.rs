use super::PendingChangeCounts;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingChangeReport {
    pub counts: PendingChangeCounts,
    pub sparse_unread: bool,
}
