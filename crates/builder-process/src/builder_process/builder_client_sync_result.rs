use super::BuilderClient;
use ::builder::SyncAnswer;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn sync_result(&self, root: &str) -> Result<SyncAnswer, WatchSyncError> {
        self.sync_result_in(root, None)
    }
}
