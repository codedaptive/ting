use std::time::Instant;

use super::BuilderClient;
use ::builder::LayerState;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn layer_state_by(
        &self,
        root: &str,
        folder: Option<&str>,
        deadline: Instant,
    ) -> Result<Option<LayerState>, WatchSyncError> {
        self.layer_state_asked(root, folder, false, deadline.saturating_duration_since(Instant::now()))
    }
}
