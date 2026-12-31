use std::path::Path;

use super::base_changed_paths::base_changed_paths;
use super::layer_base_chain_key::LAYER_BASE_CHAIN_KEY;
use super::layer_base_commit_key::LAYER_BASE_COMMIT_KEY;
use super::move_below::must_build_again;
use super::overlay_snapshot::overlay_snapshot;
use super::{ClaimedBase, OverlayError, LAYER_SCOPE_DIGEST_KEY};
use crate::engine::scope_digest;
use crate::{new_index_result, SyncResult, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};
use ::repo_state::{Revision, Vcs, VcsError};
use ::store::layer_file::LayerFileReads;
use ::store::schema::BASE_CONTENT_REVISION_KEY;
use ::store::{IndexCompletion, LayeredStore, OverlayBase, Store, StoreBatch};

pub(super) fn unreached_move(
    copy: &LayeredStore,
    live: &Store,
    claim: &ClaimedBase,
    vcs: &dyn Vcs,
    folder: &Path,
    stamp: i64,
) -> Result<Option<SyncResult>, OverlayError> {
    let stamps = (copy as &dyn OverlayBase).layer_stamps().map_err(OverlayError::Store)?;
    let state = &stamps[0].1;
    let Some(recorded) = state.recorded_revision.as_deref().filter(|rev| !rev.is_empty()) else {
        return Ok(None);
    };
    if state.completion != IndexCompletion::Complete
        || !live.held_paths().map_err(OverlayError::Store)?.is_empty()
    {
        return Ok(None);
    }
    let hides = copy.hides().map_err(OverlayError::Store)?;
    if !hides.held_paths.is_empty() || !hides.tombstones.is_empty() || !hides.pairs.is_empty()
        || !hides.hidden_edges.is_empty() || !hides.hidden_references.is_empty()
    {
        return Ok(None);
    }
    let base = Revision(claim.commit.clone());
    match base_changed_paths(vcs, folder, Some(recorded), &base) {
        Ok(paths) if !must_build_again(Some(&paths), None, "") => {}
        Ok(_) | Err(VcsError::Failed(_)) => return Ok(None),
        Err(error) => return Err(OverlayError::Vcs(error)),
    }
    let (changes, head, checkpoint) = overlay_snapshot(vcs, folder, &base, &|p| folder.join(p).symlink_metadata().is_ok())
        .map_err(OverlayError::Vcs)?;
    if !changes.changed.is_empty() || !changes.removed.is_empty() {
        return Ok(None);
    }
    copy.write_batch_with_metadata(
        &StoreBatch::default(),
        &[
            (BASE_CONTENT_REVISION_KEY, &claim.pin.to_string()),
            (LAYER_BASE_CHAIN_KEY, &claim.chain),
            (LAYER_BASE_COMMIT_KEY, &claim.commit),
            (INDEXED_AT_COMMIT_KEY, &head.0),
            (INDEXED_DIRTY_PATHS_KEY, &checkpoint),
            (LAYER_SCOPE_DIGEST_KEY, &scope_digest(vcs, folder)),
        ],
        stamp,
    ).map_err(OverlayError::Store)?;
    let mut extraction = new_index_result(0, 0.0);
    extraction.success = true;
    Ok(Some(SyncResult {
        success: true,
        cancelled: false,
        files_checked: 0,
        added: Vec::new(),
        modified: Vec::new(),
        removed: Vec::new(),
        unchanged: 0,
        failed: Vec::new(),
        not_read: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction,
        warnings: Vec::new(),
    }))
}
