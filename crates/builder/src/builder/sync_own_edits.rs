use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::same_steps::same_steps;
use ::index::overlay::{sync_current_overlay, OverlayError, REQUIRED_CHAIN_KEY};
use ::index::{IndexOptions, SyncResult};
use ::repo_state::{choose_required_chain, RequiredChain, Vcs};
use ::store::Store;

pub(super) fn sync_own_edits(
    handle: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    paths: Option<&[String]>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, OverlayError> {
    let text = handle.own_metadata(REQUIRED_CHAIN_KEY).map_err(OverlayError::Store)?;
    let recorded = text.as_deref().and_then(RequiredChain::from_record);
    let chosen = choose_required_chain(vcs, root, recorded.as_ref()).ok();
    let required_chain = match (recorded, chosen) {
        (Some(recorded), Some(chosen)) if same_steps(&recorded, &chosen) => Some(chosen),
        (recorded, _) => recorded,
    };
    let options = IndexOptions { required_chain, ..options.clone() };
    sync_current_overlay(handle, vcs, root, paths, &options, cancel)
}
