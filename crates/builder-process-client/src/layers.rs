use crate::client::BuilderClient;
use crate::rpc::client_rpc;
use builder_folder::read_writer_lock_in;
use builder_layers::read_layer_currency_in;
use builder_protocol::{BuilderRequest, CatchUpOutcome};
use host_lock::lockfile::is_process_alive;
use host_lock::writer::WRITER_LOCK_FILE;
use index_overlay::OverlayCurrency;
use std::path::Path;
use std::time::Duration;
use watch_sync_errors::WatchSyncError;

/// What `BuilderClient::layer_ready` finds of a root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerReadiness {
    /// The root is not registered as a layer over a base: it opens as an index of its own.
    NotALayer,
    /// The root is a layer whose overlay is current over its base: the stack can answer.
    Current,
    /// The root is a layer whose overlay is not current and the builder did not bring it up to date; the message
    /// says why. The stack must not answer.
    NotCurrent(String),
}

impl BuilderClient {
    /// `layer_ready_in` in the default index folder.
    pub fn layer_ready(&self, state_dir: &Path, root: &Path) -> LayerReadiness {
        self.layer_ready_in(state_dir, root, None)
    }
}

impl BuilderClient {
    /// Whether `root`'s layer in the index folder `folder` (None: the default folder; its base read in the same folder,
    /// SPEC rule 39) can answer, without writing anything here (the reader never writes; a layer that is not current
    /// never answers). Not a layer (`read_layer_currency_in` answers `None`): `NotALayer`. A current overlay:
    /// `Current`. A marked or stale one with no live process holding `root`'s `writer.pid` in that folder:
    /// `NotCurrent`, without asking. Else the builder is asked to sync `root` in that folder (`sync_result_in`, which
    /// runs a layer root's catch-up) and the currency read again: `Current` if it now is, `NotCurrent` otherwise, and
    /// when the sync fails (with its message; a reply that carries no result object is a failure). A currency that
    /// cannot be read (a base with no index in that folder among them) is `NotCurrent` with the store's message.
    pub fn layer_ready_in(&self, state_dir: &Path, root: &Path, folder: Option<&str>) -> LayerReadiness {
        match read_layer_currency_in(state_dir, root, folder) {
            Ok(None) => return LayerReadiness::NotALayer,
            Ok(Some(OverlayCurrency::Current)) => return LayerReadiness::Current,
            Ok(Some(OverlayCurrency::Marked | OverlayCurrency::Stale)) => {}
            Err(error) => return LayerReadiness::NotCurrent(error.to_string()),
        }
        let writer = read_writer_lock_in(root, folder, WRITER_LOCK_FILE).filter(|holder| is_process_alive(holder.pid));
        if writer.is_none() {
            return LayerReadiness::NotCurrent(format!("no index builder holds {}", root.display()));
        }
        if let Err(error) = self.sync_result_in(&root.to_string_lossy(), folder) {
            return LayerReadiness::NotCurrent(error.message().to_string());
        }
        match read_layer_currency_in(state_dir, root, folder) {
            Ok(Some(OverlayCurrency::Current)) => LayerReadiness::Current,
            Ok(_) => {
                LayerReadiness::NotCurrent(format!("the overlay of {} is not current after its sync", root.display()))
            }
            Err(error) => LayerReadiness::NotCurrent(error.to_string()),
        }
    }
}

impl BuilderClient {
    /// `catch_up_layer_in` in the default index folder.
    pub fn catch_up_layer(&self, root: &str, timeout: Duration) -> Result<CatchUpOutcome, WatchSyncError> {
        self.catch_up_layer_in(root, timeout, None)
    }
}

impl BuilderClient {
    /// Tessera's own (the fork has no `catchUpLayer` request): sends a `catchUpLayer` request for `root` in the index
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
        client_rpc(&self.shared, request, None)?.and_then(|value| serde_json::from_value(value).ok()).ok_or_else(|| {
            WatchSyncError::Failed("the index builder's catch-up reply is not a catch-up outcome".into())
        })
    }
}
