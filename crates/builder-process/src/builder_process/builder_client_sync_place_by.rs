use std::time::Instant;

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, QueuePlace};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn sync_place_by(
        &self,
        root: &str,
        folder: Option<&str>,
        deadline: Instant,
    ) -> Result<Option<QueuePlace>, WatchSyncError> {
        client_rpc(
            &self.shared,
            |id| BuilderRequest::SyncPlace { id, root: root.to_string(), folder: folder.map(str::to_string) },
            Some(deadline.saturating_duration_since(Instant::now())),
        )?
        .map(|result| {
            serde_json::from_value(result).map_err(|_| {
                WatchSyncError::Failed("the index builder's sync place reply is not a queue place".into())
            })
        })
        .transpose()
    }
}
