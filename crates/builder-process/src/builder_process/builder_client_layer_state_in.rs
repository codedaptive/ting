use std::time::Instant;

use super::client_rpc::SNAPSHOT_TIMEOUT;
use super::BuilderClient;
use ::builder::LayerState;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn layer_state_in(&self, root: &str, folder: Option<&str>) -> Result<Option<LayerState>, WatchSyncError> {
        self.layer_state_by(root, folder, Instant::now() + SNAPSHOT_TIMEOUT)
    }
}
