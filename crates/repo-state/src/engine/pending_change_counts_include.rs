use super::path_change::PathChange;
use super::PendingChangeCounts;

impl PendingChangeCounts {
    pub(super) fn include(&mut self, change: PathChange) {
        match change {
            PathChange::Added => self.added += 1,
            PathChange::Modified => self.modified += 1,
            PathChange::Removed => self.removed += 1,
            PathChange::Unchanged | PathChange::Restat(_) | PathChange::Absent | PathChange::Unreadable(_) => {}
        }
    }
}
