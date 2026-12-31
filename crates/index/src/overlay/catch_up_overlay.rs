use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::can_reuse::can_reuse;
use super::catch_up_prepared::catch_up_prepared;
use super::failure::failure;
use super::overlay_currency_of::overlay_currency_of;
use super::record_base_chain::record_base_chain;
use super::record_commit_only_move::record_commit_only_move;
use super::record_required_chain::record_required_chain;
use super::switch_prepared::switch_prepared;
use super::sync_current_overlay::sync_current_overlay;
use super::{base_claim, build_overlay, finish_overlay, layer_currency_over, OverlayCurrency, OverlayError};
use crate::{discard_project_index, IndexOptions, IndexProgress, SyncResult};
use ::repo_state::{Revision, Vcs, VcsError};
use ::store::{LayeredStore, OverlayBase, Store, StoreError};

#[allow(clippy::too_many_arguments)]
pub fn catch_up_overlay(
    overlay_path: &Path,
    open_base: &dyn Fn() -> Result<Box<dyn OverlayBase>, StoreError>,
    vcs: &dyn Vcs,
    folder: &Path,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<(Store, Option<SyncResult>), OverlayError> {
    let base = open_base().map_err(OverlayError::Store)?;
    let claim = base_claim(base.as_ref())?;
    let commit = Revision(claim.commit.clone());
    let build = |path: &Path, base, progress: &mut dyn FnMut(&IndexProgress)| {
        let layer = LayeredStore::create(path, base).map_err(OverlayError::Store)?;
        let (handle, result) = build_overlay(layer, claim.pin, vcs, folder, &commit, options, progress, cancel)?;
        record_base_chain(&handle, Some(&result), &claim.chain)?;
        record_required_chain(&handle, Some(&result), vcs, folder, options)?;
        Ok((handle, result))
    };
    if !overlay_path.is_file() {
        let (handle, result) = build(overlay_path, base, progress)?;
        return Ok((handle, Some(result)));
    }
    let layer = LayeredStore::open(overlay_path, base).map_err(OverlayError::Store)?;
    let currency = layer_currency_over(&layer, &claim).map_err(OverlayError::Store)?;
    match currency {
        OverlayCurrency::Marked => {
            let handle = layer.into_store();
            let result = finish_overlay(&handle, vcs, folder, &commit, options, progress, cancel)?;
            record_base_chain(&handle, result.as_ref(), &claim.chain)?;
            record_required_chain(&handle, result.as_ref(), vcs, folder, options)?;
            return Ok((handle, result));
        }
        OverlayCurrency::Current if can_reuse(&layer, vcs, folder)? => {
            let handle = layer.into_store();
            let sparse = match ::repo_state::sparse_checkout_on(vcs, folder) {
                Ok(sparse) => sparse,
                Err(VcsError::NotAWorkingCopy) => false,
                Err(error) => return Err(OverlayError::Vcs(error)),
            };
            if sparse {
                let recorded = handle.own_metadata(crate::INDEXED_AT_COMMIT_KEY).map_err(OverlayError::Store)?;
                if recorded != Some(vcs.revision(folder).map_err(OverlayError::Vcs)?.0) {
                    let result = sync_current_overlay(&handle, vcs, folder, None, options, cancel)?;
                    return Ok((handle, Some(result)));
                }
            }
            return Ok((handle, None));
        }
        OverlayCurrency::Stale
            if overlay_currency_of(&layer).map_err(OverlayError::Store)? == OverlayCurrency::Current
                && can_reuse(&layer, vcs, folder)?
                && record_commit_only_move(&layer, &claim, vcs, folder, options)? =>
        {
            return Ok((layer.into_store(), None));
        }
        _ => {}
    }
    switch_prepared(layer.into_store(), open_base, cancel, |live, prepared| {
        if currency == OverlayCurrency::Stale {
            if let Some(updated) = catch_up_prepared(
                live, prepared, open_base, &claim, vcs, folder, options, progress, cancel,
            )? {
                return Ok(updated);
            }
        }
        discard_project_index(prepared).map_err(|error| failure(prepared, error))?;
        build(prepared, open_base().map_err(OverlayError::Store)?, progress)
    })
}
