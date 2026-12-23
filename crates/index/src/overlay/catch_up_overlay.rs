use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::base_claim::base_claim;
use super::build_overlay::build_overlay;
use super::catch_up_base_moved::catch_up_base_moved;
use super::finish_overlay::finish_overlay;
use super::layer_count_changes::LAYER_COUNT_KEYS;
use super::overlay_currency::OverlayCurrency;
use super::layer_currency_over::layer_currency_over;
use super::overlay_currency_of::overlay_currency_of;
use super::record_base_chain::record_base_chain;
use super::record_commit_only_move::record_commit_only_move;
use super::record_required_chain::record_required_chain;
use super::overlay_error::OverlayError;
use super::{LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use crate::engine::scope_digest;
use crate::{
    now_ms, IndexOptions, IndexProgress, SyncResult, INDEXED_AT_COMMIT_KEY,
    INDEXED_DIRTY_PATHS_KEY,
};
use ::repo_state::{Revision, Vcs};
use ::store::schema::{BASE_CONTENT_REVISION_KEY, INDEX_INCOMPLETE_KEY};
use ::store::{IndexCompletion, LayeredStore, OverlayBase, StateRead, Store, StoreBatch};

#[allow(clippy::too_many_arguments)]
pub fn catch_up_overlay(
    overlay_path: &Path,
    base: Box<dyn OverlayBase>,
    vcs: &dyn Vcs,
    folder: &Path,
    syncing: bool,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<(Store, Option<SyncResult>), OverlayError> {
    let claim = base_claim(base.as_ref())?;
    let commit = Revision(claim.commit.clone());
    let layer = if overlay_path.is_file() {
        let layer = LayeredStore::open(overlay_path, base).map_err(OverlayError::Store)?;
        match layer_currency_over(&layer, &claim).map_err(OverlayError::Store)? {
            OverlayCurrency::Marked => {
                let handle = layer.into_store();
                let result = finish_overlay(&handle, vcs, folder, &commit, options, progress, cancel)?;
                record_base_chain(&handle, result.as_ref(), &claim.chain)?;
                record_required_chain(&handle, result.as_ref(), vcs, folder)?;
                return Ok((handle, result));
            }
            OverlayCurrency::Current
                if can_reuse(&layer, vcs, folder, syncing, claim.job_under_way)? =>
            {
                return Ok((layer.into_store(), None));
            }
            OverlayCurrency::Current | OverlayCurrency::Stale if claim.job_under_way => {
                return Err(OverlayError::BaseMoving);
            }
            OverlayCurrency::Stale
                if overlay_currency_of(&layer).map_err(OverlayError::Store)? == OverlayCurrency::Current
                    && can_reuse(&layer, vcs, folder, false, false)?
                    && record_commit_only_move(&layer, &claim, vcs, folder, options)? =>
            {
                return Ok((layer.into_store(), None));
            }
            OverlayCurrency::Stale if repin_for_catch_up(&layer, claim.pin, vcs, folder, options)? => {
                let handle = layer.into_store();
                let result = catch_up_base_moved(&handle, vcs, folder, &commit, options, progress, cancel)?;
                record_base_chain(&handle, Some(&result), &claim.chain)?;
                record_required_chain(&handle, Some(&result), vcs, folder)?;
                return Ok((handle, Some(result)));
            }
            OverlayCurrency::Current | OverlayCurrency::Stale => {
                layer.begin_index_job(options.indexed_at.unwrap_or_else(now_ms)).map_err(OverlayError::Store)?;
                let mut removed = LAYER_COUNT_KEYS.to_vec();
                removed.push(INDEXED_DIRTY_PATHS_KEY);
                layer.clear_overlay_removing(&removed).map_err(OverlayError::Store)?;
                layer
            }
        }
    } else if claim.job_under_way {
        return Err(OverlayError::BaseMoving);
    } else {
        LayeredStore::create(overlay_path, base).map_err(OverlayError::Store)?
    };
    let (handle, result) = build_overlay(layer, claim.pin, vcs, folder, &commit, options, progress, cancel)?;
    record_base_chain(&handle, Some(&result), &claim.chain)?;
    record_required_chain(&handle, Some(&result), vcs, folder)?;
    Ok((handle, Some(result)))
}

fn repin_for_catch_up(
    layer: &LayeredStore,
    pin: u64,
    vcs: &dyn Vcs,
    folder: &Path,
    options: &IndexOptions,
) -> Result<bool, OverlayError> {
    let stamp = options.indexed_at.unwrap_or_else(now_ms);
    let was_complete = match layer.read_one_state(|_| Ok(())).map_err(OverlayError::Store)? {
        StateRead::Read { states, .. } => {
            states.first().is_some_and(|own| own.completion == IndexCompletion::Complete)
        }
        StateRead::Unsettled { .. } => false,
    };
    layer
        .write_batch_with_metadata(
            &StoreBatch::default(),
            &[
                (BASE_CONTENT_REVISION_KEY, &pin.to_string()),
                (OVERLAY_BUILD_KEY, "1"),
                (INDEX_INCOMPLETE_KEY, &stamp.to_string()),
            ],
            stamp,
        )
        .map_err(OverlayError::Store)?;
    if !was_complete {
        return Ok(false);
    }
    let commit = layer.own_metadata(INDEXED_AT_COMMIT_KEY).map_err(OverlayError::Store)?;
    if commit.unwrap_or_default().is_empty() {
        return Ok(false);
    }
    can_reuse(layer, vcs, folder, false, false)
}

fn can_reuse(
    layer: &LayeredStore,
    vcs: &dyn Vcs,
    folder: &Path,
    syncing: bool,
    moving: bool,
) -> Result<bool, OverlayError> {
    let own = |key| layer.own_metadata(key).map_err(OverlayError::Store);
    if own(INDEXED_DIRTY_PATHS_KEY)?.is_none() {
        return Ok(false);
    }
    if !own(LAYER_SCOPE_DIGEST_KEY)?
        .is_some_and(|digest| !digest.is_empty() && digest == scope_digest(vcs, folder))
    {
        return Ok(false);
    }
    Ok(!(syncing && moving))
}
