use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn queue_empty(&self) -> Result<bool, WatchSyncError> {
        {
            let state = self.shared.lock();
            if !state.up && (!state.held.is_empty() || !state.building.is_empty()) {
                return Ok(false);
            }
        }
        let result = client_rpc(
            &self.shared,
            |id| BuilderRequest::QueueEmpty { id },
            Some(self.shared.options.timings.ensure_timeout),
        )?;
        result
            .as_ref()
            .and_then(|reply| reply.get("empty"))
            .and_then(serde_json::Value::as_bool)
            .ok_or_else(|| WatchSyncError::Failed("the index builder's queue-empty reply has no empty flag".into()))
    }
}
