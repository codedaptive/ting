//! `ChangeCounts`: how far the working tree has moved from the index.

/// The files added, modified and removed on disk since they were indexed (the fork's `PendingChangeCounts`, which
/// `status` prints as "Changes since index").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChangeCounts {
    pub added: usize,
    pub modified: usize,
    pub removed: usize,
}
