//! `PendingSet`: the changes seen since the last change set was emitted.

use std::collections::BTreeMap;

/// Each changed source path (root-relative) with whether its first event in this burst was a create, plus the
/// request for a full rescan. Emptied by `take` when the burst is emitted.
#[derive(Debug, Default)]
pub struct PendingSet {
    pub(super) paths: BTreeMap<String, bool>,
    pub(super) full_rescan: bool,
}

impl PendingSet {
    /// Ask the consumer to reconcile the tree on the next emission.
    pub fn request_rescan(&mut self) {
        self.full_rescan = true;
    }

    /// Count distinct source paths for the adaptive debounce.
    pub fn path_count(&self) -> usize {
        self.paths.len()
    }
}
