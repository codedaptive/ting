//! `PendingSet::take`: turn the burst into a `ChangeSet` and start a new one.

use std::path::Path;

use super::pending_set::PendingSet;
use super::ChangeSet;

impl PendingSet {
    /// Empties the set into a `ChangeSet`, classifying each path by whether it exists under `root` now, links
    /// followed: a link whose target is gone counts as gone, as discovery skips such links. See `ChangeSet` for the
    /// rules.
    pub fn take(&mut self, root: &Path) -> ChangeSet {
        let mut set = ChangeSet { full_rescan: std::mem::take(&mut self.full_rescan), ..ChangeSet::default() };
        for (rel, created) in std::mem::take(&mut self.paths) {
            let exists = std::fs::metadata(root.join(&rel)).is_ok();
            match (exists, created) {
                (true, true) => set.added.push(rel),
                (true, false) => set.changed.push(rel),
                (false, _) => set.removed.push(rel),
            }
        }
        set
    }
}
