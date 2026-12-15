use crate::client::BuilderClient;
use crate::rpc::client_rpc_with_progress;
use crate::tracking::client_key;
use builder_protocol::{BuilderRequest, InitAnswer};
use index_data::IndexResult;
use index_data::IndexProgress;
use watch_sync_errors::WatchSyncError;

impl BuilderClient {
    /// `index_in` in the default index folder, `quiet` passed on.
    pub fn index(&self, root: &str, quiet: bool) -> Result<IndexResult, WatchSyncError> {
        self.index_in(root, None, quiet)
    }
}

impl BuilderClient {
    /// Forgets `root` in the index folder `folder` (None: the default folder) first, as `release_in` does (held,
    /// building and its freshness): the builder lets go of that hold to rebuild it and does not hold it afterwards, so
    /// a restart must not take it again. Then sends an `index` request for `root` in that folder and blocks until the
    /// builder answers or exits, with no timeout, since the answer comes after the index's whole rebuild from nothing.
    /// With `quiet`, the request asks the rebuild to neither write nor remove the index folder's `errors.log`.
    /// Answers the rebuild's `IndexResult`, which may report a build that did not succeed. Fails with the builder's
    /// failure, its message kept; `Failed` when the reply carries no `IndexResult`, or when the builder is down past
    /// the up wait, exits or is stopped first. The root stays forgotten in that folder client-side whatever the
    /// answer; the next `ensure_in` there holds it again. It is `index_in_with_progress` with the progress ignored.
    pub fn index_in(&self, root: &str, folder: Option<&str>, quiet: bool) -> Result<IndexResult, WatchSyncError> {
        self.index_in_with_progress(root, folder, quiet, &mut |_| {})
    }
}

impl BuilderClient {
    /// `index_in` (its forgetting of the hold before and after, its request, its wait with no timeout and its
    /// answers), handing `progress` the rebuild's progress reports (phase changes, thinned per-file progress, scan
    /// counts and pulses) in order on the calling thread, all of them before the call returns.
    pub fn index_in_with_progress(
        &self,
        root: &str,
        folder: Option<&str>,
        quiet: bool,
        progress: &mut dyn FnMut(&IndexProgress),
    ) -> Result<IndexResult, WatchSyncError> {
        let key = client_key(root, folder);
        {
            let mut state = self.shared.lock();
            state.held.remove(&key);
            state.building.retain(|(k, _)| k != &key);
            state.fresh.remove(&key);
        }
        let request =
            |id| BuilderRequest::Index { id, root: root.to_string(), folder: folder.map(str::to_string), quiet };
        let result = client_rpc_with_progress(&self.shared, request, None, Some(progress));
        // A freshness push the builder sent before its reply describes no hold now.
        self.shared.lock().fresh.remove(&key);
        result?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder's index reply is not a build answer".into()))
    }
}

impl BuilderClient {
    /// `init_in` in the default index folder.
    pub fn init(&self, root: &str) -> Result<InitAnswer, WatchSyncError> {
        self.init_in(root, None)
    }
}

impl BuilderClient {
    /// Sends an `init` request for `root` in the index folder `folder` (None: the default folder) and blocks until
    /// the builder answers or exits, with no timeout, since the answer comes after a whole cold build. Answers the
    /// reply's `InitAnswer`: `AlreadyInitialized` when the root had an index in that folder, `Built` with the build's
    /// counts otherwise (a build that did not succeed is still `Built`). Fails with the builder's failure, its message
    /// kept; `Failed` when the reply carries no `InitAnswer`, or when the builder is down past the up wait, exits or is
    /// stopped first. It is `init_in_with_progress` with the progress ignored.
    pub fn init_in(&self, root: &str, folder: Option<&str>) -> Result<InitAnswer, WatchSyncError> {
        self.init_in_with_progress(root, folder, &mut |_| {})
    }
}

impl BuilderClient {
    /// `init_in` (its request, its wait with no timeout and its answers), handing `progress` the build's progress
    /// reports (phase changes, thinned per-file progress, scan counts and pulses) in order on the calling thread, all
    /// of them before the call returns. A root that already had an index in that folder gets none; a call joined to
    /// a build of that root already under way gets the reports from then on.
    pub fn init_in_with_progress(
        &self,
        root: &str,
        folder: Option<&str>,
        progress: &mut dyn FnMut(&IndexProgress),
    ) -> Result<InitAnswer, WatchSyncError> {
        let request = |id| BuilderRequest::Init { id, root: root.to_string(), folder: folder.map(str::to_string) };
        client_rpc_with_progress(&self.shared, request, None, Some(progress))?
            .and_then(|result| serde_json::from_value(result).ok())
            .ok_or_else(|| WatchSyncError::Failed("the index builder's init reply is not an init answer".into()))
    }
}
