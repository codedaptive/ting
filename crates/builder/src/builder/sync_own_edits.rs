use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::same_steps::same_steps;
use ::index::overlay::{sync_current_overlay, OverlayError, LAYER_SCOPE_DIGEST_KEY, REQUIRED_CHAIN_KEY};
use ::index::{now_ms, IndexOptions, SyncResult};
use ::repo_state::{choose_required_chain, scope_digest, RequiredChain, Vcs};
use ::store::Store;

pub(super) fn sync_own_edits(
    handle: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    paths: Option<&[String]>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, OverlayError> {
    let own = |key| handle.own_metadata(key).map_err(OverlayError::Store);
    let recorded = own(REQUIRED_CHAIN_KEY)?.as_deref().and_then(RequiredChain::from_record);
    let chosen = choose_required_chain(vcs, root, recorded.as_ref()).ok();
    let required_chain = match (recorded, chosen) {
        (Some(recorded), Some(chosen)) if same_steps(&recorded, &chosen) => Some(chosen),
        (recorded, _) => recorded,
    };
    if own(LAYER_SCOPE_DIGEST_KEY)? != Some(scope_digest(vcs, root)) {
        handle.begin_index_job(now_ms()).map_err(OverlayError::Store)?;
    }
    let options = IndexOptions { required_chain, ..options.clone() };
    sync_current_overlay(handle, vcs, root, paths, &options, cancel)
}
