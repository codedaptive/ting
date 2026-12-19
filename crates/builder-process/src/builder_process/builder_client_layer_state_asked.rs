use std::time::Instant;

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, LayerState};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub(super) fn layer_state_asked(
        &self,
        root: &str,
        folder: Option<&str>,
        ask: bool,
        deadline: Instant,
    ) -> Result<Option<LayerState>, WatchSyncError> {
        client_rpc(
            &self.shared,
            |id| BuilderRequest::LayerState { id, root: root.to_string(), folder: folder.map(str::to_string), ask },
            Some(deadline.saturating_duration_since(Instant::now())),
        )?
        .map(|result| {
            serde_json::from_value(result)
                .map_err(|_| WatchSyncError::Failed(format!("invalid layer state reply for {root}")))
        })
        .transpose()
    }
}
