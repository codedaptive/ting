use super::client_key::client_key;
use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, IndexRemoval};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    pub fn remove_index_entries_in(
        &self,
        root: &str,
        folder: Option<&str>,
    ) -> Result<IndexRemoval, WatchSyncError> {
        let key = client_key(root, folder);
        {
            let mut state = self.shared.lock();
            state.held.remove(&key);
            state.building.retain(|(k, _)| k != &key);
            state.fresh.remove(&key);
        }
        let result = client_rpc(
            &self.shared,
            |id| BuilderRequest::RemoveIndex {
                id,
                root: root.to_string(),
                folder: folder.map(str::to_string),
            },
            None,
        );
        self.shared.lock().fresh.remove(&key);
        result?
            .and_then(|result| serde_json::from_value::<IndexRemoval>(result).ok())
            .ok_or_else(|| {
                WatchSyncError::Failed(
                    "the index builder's removeIndex reply is not an index removal".into(),
                )
            })
    }
}
