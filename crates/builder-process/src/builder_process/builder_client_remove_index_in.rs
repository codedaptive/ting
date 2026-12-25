use super::BuilderClient;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn remove_index_in(&self, root: &str, folder: Option<&str>) -> Result<bool, WatchSyncError> {
        self.remove_index_entries_in(root, folder)
            .map(|removal| removal.removed)
    }
}
