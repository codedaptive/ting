use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::base_changed_paths::base_changed_paths;
use super::catch_up_base_moved::catch_up_base_moved;
use super::can_reuse::can_reuse;
use super::layer_base_commit_key::LAYER_BASE_COMMIT_KEY;
use super::layer_base_from::layer_base_from;
use super::move_below::must_build_again;
use super::record_base_chain::record_base_chain;
use super::record_required_chain::record_required_chain;
use super::unreached_move::unreached_move;
use super::{ClaimedBase, OverlayError, OVERLAY_BUILD_KEY};
use crate::{now_ms, IndexOptions, IndexProgress, SyncResult, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{Revision, Vcs, VcsError};
use ::store::schema::BASE_CONTENT_REVISION_KEY;
use ::store::{IndexCompletion, LayeredStore, OverlayBase, Store, StoreBatch, StoreError};

#[allow(clippy::too_many_arguments)]
pub fn catch_up_prepared(
    live: &Store,
    prepared: &Path,
    open_base: &dyn Fn() -> Result<Box<dyn OverlayBase>, StoreError>,
    claim: &ClaimedBase,
    vcs: &dyn Vcs,
    folder: &Path,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<Option<(Store, SyncResult)>, OverlayError> {
    live.snapshot_graph(prepared).map_err(OverlayError::Store)?;
    let base = open_base().map_err(OverlayError::Store)?;
    let copy = LayeredStore::open(prepared, base).map_err(OverlayError::Store)?;
    let stamp = options.indexed_at.unwrap_or_else(now_ms);
    let base = Revision(claim.commit.clone());
    if options.identity.is_none() {
        if let Some(result) = unreached_move(&copy, live, claim, vcs, folder, stamp)? {
            return Ok(Some((copy.into_store(), result)));
        }
    }
    copy.write_batch_with_metadata(
        &StoreBatch::default(),
        &[(BASE_CONTENT_REVISION_KEY, &claim.pin.to_string()), (OVERLAY_BUILD_KEY, "1")],
        stamp,
    ).map_err(OverlayError::Store)?;
    if copy.own_completion().map_err(OverlayError::Store)? != IndexCompletion::Complete
        || !can_reuse(&copy, vcs, folder)?
    {
        return Ok(None);
    }
    let own = |key| copy.own_metadata(key).map_err(OverlayError::Store);
    let commit = own(INDEXED_AT_COMMIT_KEY)?;
    if commit.as_deref().unwrap_or_default().is_empty() {
        return Ok(None);
    }
    let recorded = layer_base_from(own(LAYER_BASE_COMMIT_KEY)?, commit);
    let moved = match base_changed_paths(vcs, folder, recorded.as_deref(), &base) {
        Ok(paths) => paths,
        Err(VcsError::Failed(_)) => return Ok(None),
        Err(error) => return Err(OverlayError::Vcs(error)),
    };
    if must_build_again(Some(&moved), None, "") {
        return Ok(None);
    }
    copy.begin_index_job(stamp).map_err(OverlayError::Store)?;
    let handle = copy.into_store();
    let result = catch_up_base_moved(&handle, vcs, folder, &base, moved, options, progress, cancel)?;
    record_base_chain(&handle, Some(&result), &claim.chain)?;
    record_required_chain(&handle, Some(&result), vcs, folder, options)?;
    Ok(Some((handle, result)))
}
