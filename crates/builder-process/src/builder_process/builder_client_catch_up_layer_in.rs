//! `BuilderClient::catch_up_layer_in`: have the builder catch a held root's index in a folder up, waiting a bounded
//! time.

use std::time::Duration;

use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::{BuilderRequest, CatchUpOutcome};
use ::watch_sync::WatchSyncError;

impl BuilderClient {
    /// Ting's own (the fork has no `catchUpLayer` request): sends a `catchUpLayer` request for `root` in the index
    /// folder `folder` (None: the default folder; the layer's bases are read in the same folder, SPEC rule 39) with
    /// `timeoutMs` the whole milliseconds of `timeout` (saturated at `u64::MAX`), and answers the builder's
    /// `CatchUpOutcome`: `CaughtUp` when the catch-up finished within the bound, `TimedOut` when it did not. The client
    /// sets no answer timeout of its own: the builder bounds its wait by `timeoutMs` and answers `TimedOut`, so a slow
    /// catch-up comes back as that outcome, never as a client-side "did not answer" failure. Fails with `Failed`
    /// saying the reply is not a catch-up outcome when it has no result or another one; with the builder's failure,
    /// its kind kept (`NotHeld`; `LockUnavailable` for a root another process owns at the start; `TimedOut` for
    /// another writer's lock met within the bound; `Failed` when the root is released or the builder stops first,
    /// contention included, when a contended catch-up got no retry, when the queue refuses the job, or with the job's
    /// own failure); and with `Failed` when the builder is down past the up wait, exits or is stopped first.
    pub fn catch_up_layer_in(
        &self,
        root: &str,
        timeout: Duration,
        folder: Option<&str>,
    ) -> Result<CatchUpOutcome, WatchSyncError> {
        let timeout_ms = u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX);
        let request = |id| BuilderRequest::CatchUpLayer {
            id,
            root: root.to_string(),
            timeout_ms,
            folder: folder.map(str::to_string),
        };
        client_rpc(&self.shared, request, None)?
            .and_then(|value| serde_json::from_value(value).ok())
            .ok_or_else(|| {
                WatchSyncError::Failed("the index builder's catch-up reply is not a catch-up outcome".into())
            })
    }
}
