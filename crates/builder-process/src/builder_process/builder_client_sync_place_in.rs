use std::time::Instant;

use super::client_rpc::SNAPSHOT_TIMEOUT;
use super::BuilderClient;
use ::builder::QueuePlace;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn sync_place_in(&self, root: &str, folder: Option<&str>) -> Result<Option<QueuePlace>, WatchSyncError> {
        self.sync_place_by(root, folder, Instant::now() + SNAPSHOT_TIMEOUT)
    }
}
