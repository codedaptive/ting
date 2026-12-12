use super::client_key::client_key;
use super::client_rpc_with_progress::client_rpc_with_progress;
use super::{BuildEvent, BuilderClient};
use ::builder::{BuildAnswer, BuilderRequest};
use ::index::IndexProgress;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn index_in_with_progress(
        &self,
        root: &str,
        folder: Option<&str>,
        quiet: bool,
        progress: &mut dyn FnMut(&IndexProgress),
    ) -> Result<BuildAnswer, WatchSyncError> {
        let key = client_key(root, folder);
        {
            let mut state = self.shared.lock();
            state.held.remove(&key);
            state.open_held.remove(&key);
            state.building.retain(|(k, _)| k != &key);
            state.fresh.remove(&key);
        }
        let request =
            |id| BuilderRequest::Index { id, root: root.to_string(), folder: folder.map(str::to_string), quiet };
        let mut events = |event: &BuildEvent| {
            if let BuildEvent::Progress(report) = event {
                progress(report);
            }
        };
        let result = client_rpc_with_progress(&self.shared, request, None, Some(&mut events));
        self.shared.lock().fresh.remove(&key);
        result?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder's index reply is not a build answer".into()))
    }
}
