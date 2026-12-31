//! `BuilderClient::index_in`: rebuild an initialized root's index in a folder through the builder. Its folder and
//! quiet flag need the zone's real builder: proved in crates/ccting/tests/sync/builder_process.rs by
//! zit_index_in_uses_the_requested_folder_and_quiet_flag.

use super::BuilderClient;
use ::builder::BuildAnswer;
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// Forgets `root` in the index folder `folder` (None: the default folder) first, as `release_in` does (held,
    /// building and its freshness): the builder lets go of that hold to rebuild it and does not hold it afterwards, so
    /// a restart must not take it again. Then sends an `index` request for `root` in that folder and blocks until the
    /// builder answers or exits, with no timeout, since the answer comes after the index's whole rebuild from nothing.
    /// With `quiet`, the request asks the rebuild to neither write nor remove the index folder's `errors.log`.
    /// Answers the rebuild's `BuildAnswer`, which may report a build that did not succeed. Fails with the builder's
    /// failure, its message kept; `Failed` when the reply carries no `BuildAnswer`, or when the builder is down past
    /// the up wait, exits or is stopped first. The root stays forgotten in that folder client-side whatever the
    /// answer; the next `ensure_in` there holds it again. It is `index_in_with_progress` with the progress ignored.
    pub fn index_in(&self, root: &str, folder: Option<&str>, quiet: bool) -> Result<BuildAnswer, WatchSyncError> {
        self.index_in_with_progress(root, folder, quiet, &mut |_| {})
    }
}
