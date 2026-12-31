use std::time::Duration;

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, QueuePlace};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub(super) fn queue_place_asked(
        &self,
        root: &str,
        folder: Option<&str>,
        ask: bool,
        timeout: Duration,
    ) -> Result<QueuePlace, WatchSyncError> {
        client_rpc(
            &self.shared,
            |id| BuilderRequest::QueuePlace { id, root: root.to_string(), folder: folder.map(str::to_string), ask },
            Some(timeout),
        )?
        .and_then(|result| serde_json::from_value(result).ok())
        .ok_or_else(|| WatchSyncError::Failed("the index builder's queue place reply is not a queue place".into()))
    }
}
