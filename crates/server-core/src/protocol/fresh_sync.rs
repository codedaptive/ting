use super::{FreshSyncError, FreshSyncRace, PathsSyncRace, QueuePlace};
use std::path::Path;
use std::time::Duration;

pub trait FreshSync: Send + Sync {
    fn hold(&self, _root: &Path) {}

    fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError>;

    fn queued_place(&self) -> Option<QueuePlace> {
        None
    }

    fn nothing_pending(&self, _root: &Path) -> bool {
        false
    }

    fn pending_files(&self, _root: &Path) -> Option<Vec<String>> {
        None
    }

    fn sync_within(&self, root: &Path, _within: Duration) -> Result<usize, FreshSyncError> {
        self.sync_now(root)
    }

    fn sync_racing(&self, root: &Path, within: Duration) -> FreshSyncRace {
        FreshSyncRace::Done(self.sync_within(root, within))
    }

    fn sync_paths(&self, _root: &Path, _paths: &[String]) -> Result<::builder::PathsSync, FreshSyncError> {
        Err(FreshSyncError::NoBuilder)
    }

    fn sync_paths_racing(&self, root: &Path, paths: &[String], _within: Duration) -> PathsSyncRace {
        PathsSyncRace::Done(self.sync_paths(root, paths))
    }
}
