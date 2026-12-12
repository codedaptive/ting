use super::client_rpc_with_progress::client_rpc_with_progress;
use super::{BuildEvent, BuilderClient};
use ::builder::{BuilderRequest, InitAnswer};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn init_in_with_events(
        &self,
        root: &str,
        folder: Option<&str>,
        events: &mut dyn FnMut(&BuildEvent),
    ) -> Result<InitAnswer, WatchSyncError> {
        let request = |id| BuilderRequest::Init { id, root: root.to_string(), folder: folder.map(str::to_string) };
        client_rpc_with_progress(&self.shared, request, None, Some(events))?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder's init reply is not an init answer".into()))
    }
}
