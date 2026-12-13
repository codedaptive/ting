//! `PendingSet::record`: note one source path's event.

use super::pending_set::PendingSet;

impl PendingSet {
    /// Adds `rel` to the burst. Only the first event of a path in a burst says whether it was created, so a create
    /// followed by writes stays a create and a write followed by a re-create stays a change.
    pub fn record(&mut self, rel: &str, created: bool) {
        self.paths.entry(rel.to_string()).or_insert(created);
    }
}
