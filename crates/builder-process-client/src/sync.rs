use crate::client::BuilderClient;
use crate::rpc::client_rpc;
use builder_protocol::BuilderRequest;
use index_data::SyncResult;
use tool_protocol::PathsSync;
use watch_sync_errors::WatchSyncError;

impl BuilderClient {
    /// `sync_paths_in` in the default index folder.
    pub fn sync_paths(&self, root: &str, paths: &[String]) -> Result<PathsSync, WatchSyncError> {
        self.sync_paths_in(root, paths, None)
    }
}

impl BuilderClient {
    /// Sends a `syncPaths` request for `paths` under `root` in the index folder `folder` (None: the default folder) and
    /// blocks until the builder answers or exits, with no timeout, as `sync_result_in` does. Answers the reply's result
    /// as a `PathsSync`; fails with `Failed` saying the reply is not a paths-sync answer when it has no result or
    /// another one. Every other failure is `client_rpc`'s: the builder's failure with its kind and message kept
    /// (`NotHeld`, `LockUnavailable`, `Failed`), or `Failed` when the builder is down past the up wait, exits or is
    /// stopped first.
    pub fn sync_paths_in(
        &self,
        root: &str,
        paths: &[String],
        folder: Option<&str>,
    ) -> Result<PathsSync, WatchSyncError> {
        let request = |id| BuilderRequest::SyncPaths {
            id,
            root: root.to_string(),
            paths: paths.to_vec(),
            folder: folder.map(str::to_string),
        };
        client_rpc(&self.shared, request, None)?.and_then(|value| serde_json::from_value(value).ok()).ok_or_else(|| {
            WatchSyncError::Failed("the index builder's syncPaths reply is not a paths-sync answer".into())
        })
    }
}

impl BuilderClient {
    /// `sync_result_in` in the default index folder.
    pub fn sync_result(&self, root: &str) -> Result<Option<SyncResult>, WatchSyncError> {
        self.sync_result_in(root, None)
    }
}

impl BuilderClient {
    /// Sends a `sync` request for `root` in the index folder `folder` (None: the default folder), a sync job at sync
    /// priority, and blocks until the builder answers or exits, with no timeout. Answers the reply's `sync` object:
    /// `Some` for a sync that ran, `None` when the reply has no `sync`, since another process owns the root and syncs
    /// it. Fails with the builder's failure, its message kept (`NotHeld` when the builder does not hold the root in
    /// that folder, `LockUnavailable` for contention); `Failed` when the reply carries no result object or a `sync`
    /// that is not a `SyncResult`, or when the builder is down past the up wait, exits or is stopped first.
    pub fn sync_result_in(&self, root: &str, folder: Option<&str>) -> Result<Option<SyncResult>, WatchSyncError> {
        let not_a_sync = || WatchSyncError::Failed("the index builder's sync reply is not a sync result".into());
        let request = |id| BuilderRequest::Sync { id, root: root.to_string(), folder: folder.map(str::to_string) };
        let result = client_rpc(&self.shared, request, None)?;
        match result.as_ref().and_then(serde_json::Value::as_object).ok_or_else(not_a_sync)?.get("sync") {
            None => Ok(None),
            Some(sync) => serde_json::from_value(sync.clone()).map(Some).map_err(|_| not_a_sync()),
        }
    }
}
