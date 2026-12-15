use crate::client::BuilderClient;
use crate::rpc::client_rpc;
use crate::tracking::client_key;
use builder_protocol::BuilderRequest;
use watch_sync_errors::WatchSyncError;

impl BuilderClient {
    /// `release_in` in the default index folder.
    pub fn release(&self, root: &str) {
        self.release_in(root, None)
    }
}

impl BuilderClient {
    /// Ask the builder to stop the watcher of `root`'s hold in the index folder `folder` (None: the default folder),
    /// close that index and free its `writer.pid`; the root's holds in other folders stay. Wait for the reply at most
    /// `stop_wait`, so server shutdown does not wait indefinitely for an unanswered reply. A timeout does not confirm
    /// release of the slot. Forget the root in that folder first so a restart does not take it again. Return at once
    /// if down. Never fails.
    pub fn release_in(&self, root: &str, folder: Option<&str>) {
        let key = client_key(root, folder);
        let up = {
            let mut state = self.shared.lock();
            state.held.remove(&key);
            state.building.retain(|(k, _)| k != &key);
            state.fresh.remove(&key);
            state.up
        };
        if !up {
            return;
        }
        let _ = client_rpc(
            &self.shared,
            |id| BuilderRequest::Release { id, root: root.to_string(), folder: folder.map(str::to_string) },
            Some(self.shared.options.timings.stop_wait),
        );
        // A freshness push the builder sent before its reply describes no hold now.
        self.shared.lock().fresh.remove(&key);
    }
}

impl BuilderClient {
    /// `remove_index_in` in the default index folder.
    pub fn remove_index(&self, root: &str) -> Result<bool, WatchSyncError> {
        self.remove_index_in(root, None)
    }
}

impl BuilderClient {
    /// Forgets `root` in the index folder `folder` (None: the default folder) first, as `release_in` does (held,
    /// building and its freshness), so a restart does not take it again; then sends a `removeIndex` request for that
    /// folder and blocks until the builder answers or exits, with no timeout, since the builder waits out the hold's
    /// running job before it deletes the index folder. Answers the reply's `removed`: whether an index folder was
    /// deleted. Fails with the builder's failure, its message kept; `Failed` when the reply carries no `removed` flag,
    /// or when the builder is down past the up wait, exits or is stopped first. The root stays forgotten in that
    /// folder client-side whatever the answer.
    pub fn remove_index_in(&self, root: &str, folder: Option<&str>) -> Result<bool, WatchSyncError> {
        let key = client_key(root, folder);
        {
            let mut state = self.shared.lock();
            state.held.remove(&key);
            state.building.retain(|(k, _)| k != &key);
            state.fresh.remove(&key);
        }
        let request =
            |id| BuilderRequest::RemoveIndex { id, root: root.to_string(), folder: folder.map(str::to_string) };
        let result = client_rpc(&self.shared, request, None);
        // A freshness push the builder sent before its reply describes no hold now.
        self.shared.lock().fresh.remove(&key);
        result?
            .and_then(|result| result.get("removed").and_then(serde_json::Value::as_bool))
            .ok_or_else(|| WatchSyncError::Failed("the index builder's removeIndex reply is not a removed flag".into()))
    }
}
