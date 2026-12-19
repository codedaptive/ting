use std::time::Instant;

use super::client_rpc::SNAPSHOT_TIMEOUT;
use super::BuilderClient;
use ::builder::LayerState;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn layer_state_in(&self, root: &str, folder: Option<&str>, ask: bool) -> Result<Option<LayerState>, WatchSyncError> {
        self.layer_state_asked(root, folder, ask, Instant::now() + SNAPSHOT_TIMEOUT)
    }
}
