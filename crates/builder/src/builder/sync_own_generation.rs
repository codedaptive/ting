use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::open_pinned_chain::open_pinned_chain;
use super::own_generation_failure::own_generation_failure;
use ::index::overlay::{sync_current_overlay, OverlayError, LAYER_SCOPE_DIGEST_KEY};
use ::index::{IndexOptions, SyncResult};
use ::repo_state::{scope_digest, Vcs, VcsError};
use ::store::{LayeredStore, Store, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

pub(super) fn sync_own_generation(
    state_dir: &Path,
    vcs: &dyn Vcs,
    root: &Path,
    file: &Path,
    pins: &[(String, String)],
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<Option<(Store, SyncResult)>, WatchSyncError> {
    let base = open_pinned_chain(state_dir, pins).map_err(|e| classify_store_error(&e))?;
    let layer = match LayeredStore::open(file, base) {
        Ok(layer) => layer,
        Err(StoreError::NoIndex { .. } | StoreError::SchemaVersion { .. } | StoreError::IncompatibleStore { .. }) => {
            return Ok(None);
        }
        Err(error) => return Err(classify_store_error(&error)),
    };
    let recorded = layer.own_metadata(LAYER_SCOPE_DIGEST_KEY).map_err(|e| classify_store_error(&e))?;
    if recorded != Some(scope_digest(vcs, root)) {
        return Ok(None);
    }
    let store = layer.into_store();
    match sync_current_overlay(&store, vcs, root, None, options, cancel) {
        Ok(synced) => Ok(Some((store, synced))),
        Err(OverlayError::NoRevision | OverlayError::Vcs(VcsError::Failed(_))) => Ok(None),
        Err(error) => Err(own_generation_failure(root, error)),
    }
}
