use std::path::Path;

use super::base_changed_paths::base_changed_paths;
use super::layer_base_chain_key::LAYER_BASE_CHAIN_KEY;
use super::layer_base_commit_key::LAYER_BASE_COMMIT_KEY;
use super::overlay_snapshot::overlay_snapshot;
use super::{layer_base_moved, layer_commit_moved, ClaimedBase, OverlayError};
use crate::{now_ms, IndexOptions, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};
use ::repo_state::{Revision, Vcs};
use ::store::{LayeredStore, StoreBatch};

pub(super) fn record_commit_only_move(
    layer: &LayeredStore,
    claim: &ClaimedBase,
    vcs: &dyn Vcs,
    folder: &Path,
    options: &IndexOptions,
) -> Result<bool, OverlayError> {
    let own = |key| layer.own_metadata(key).map_err(OverlayError::Store);
    if layer_base_moved(own(LAYER_BASE_CHAIN_KEY)?.as_deref(), &claim.chain) {
        return Ok(false);
    }
    let recorded = own(LAYER_BASE_COMMIT_KEY)?;
    if !layer_commit_moved(recorded.as_deref(), &claim.commit)
        || !base_changed_paths(vcs, folder, recorded.as_deref(), &Revision(claim.commit.clone()))
            .is_ok_and(|paths| paths.is_empty())
    {
        return Ok(false);
    }
    let from = Revision(own(INDEXED_AT_COMMIT_KEY)?.unwrap_or_default());
    let Ok((changes, head, checkpoint)) = overlay_snapshot(vcs, folder, &from, &|p| {
        folder.join(p).symlink_metadata().is_ok()
    }) else {
        return Ok(false);
    };
    if !changes.changed.is_empty()
        || !changes.removed.is_empty()
        || head != from
        || own(INDEXED_DIRTY_PATHS_KEY)?.as_deref() != Some(checkpoint.as_str())
    {
        return Ok(false);
    }
    layer
        .write_batch_with_metadata(
            &StoreBatch::default(),
            &[(LAYER_BASE_COMMIT_KEY, claim.commit.as_str())],
            options.indexed_at.unwrap_or_else(now_ms),
        )
        .map_err(OverlayError::Store)?;
    Ok(true)
}
