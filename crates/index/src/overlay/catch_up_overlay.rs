use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::base_claim::base_claim;
use super::build_overlay::build_overlay;
use super::finish_overlay::finish_overlay;
use super::layer_count_changes::LAYER_COUNT_KEYS;
use super::overlay_currency::OverlayCurrency;
use super::overlay_currency_of::overlay_currency_of;
use super::overlay_error::OverlayError;
use super::LAYER_SCOPE_DIGEST_KEY;
use crate::engine::scope_digest;
use crate::{now_ms, IndexOptions, IndexProgress, SyncResult};
use ::repo_state::{Revision, Vcs};
use ::store::{LayeredStore, OverlayBase, Store};
use super::folder_is_sparse::folder_is_sparse;
use super::folder_sparseness::FolderSparseness;
use crate::{INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY, NOT_INDEXED_PASSED_OVER_KEY};

#[allow(clippy::too_many_arguments)]
pub fn catch_up_overlay(
    overlay_path: &Path,
    base: Box<dyn OverlayBase>,
    vcs: &dyn Vcs,
    folder: &Path,
    refresh: bool,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<(Store, Option<SyncResult>), OverlayError> {
    let claim = base_claim(base.as_ref())?;
    let commit = Revision(claim.commit);
    let layer = if overlay_path.is_file() {
        let layer = LayeredStore::open(overlay_path, base).map_err(OverlayError::Store)?;
        match overlay_currency_of(&layer).map_err(OverlayError::Store)? {
            OverlayCurrency::Marked => {
                let handle = layer.into_store();
                let result = finish_overlay(&handle, vcs, folder, &commit, options, progress, cancel)?;
                return Ok((handle, result));
            }
            OverlayCurrency::Current
                if can_reuse(&layer, vcs, folder, refresh, claim.job_under_way)? =>
            {
                return Ok((layer.into_store(), None));
            }
            OverlayCurrency::Current | OverlayCurrency::Stale if claim.job_under_way => {
                return Err(OverlayError::BaseMoving);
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
    Ok((handle, Some(result)))
}

fn can_reuse(
    layer: &LayeredStore,
    vcs: &dyn Vcs,
    folder: &Path,
    refresh: bool,
    moving: bool,
) -> Result<bool, OverlayError> {
    let own = |key| layer.own_metadata(key).map_err(OverlayError::Store);
    let Some(checkpoint) = own(INDEXED_DIRTY_PATHS_KEY)? else {
        return Ok(false);
    };
    if !own(LAYER_SCOPE_DIGEST_KEY)?.is_some_and(|digest| !digest.is_empty() && digest == scope_digest(vcs, folder)) {
        return Ok(false);
    }
    if !refresh {
        return Ok(true);
    }
    if moving || own(NOT_INDEXED_PASSED_OVER_KEY)?.is_none() || folder_is_sparse(vcs, folder) != FolderSparseness::Whole {
        return Ok(false);
    }
    let head = vcs.revision(folder).map_err(OverlayError::Vcs)?;
    let clean = serde_json::json!({"commit": head.0, "paths": []}).to_string();
    Ok(checkpoint == clean && own(INDEXED_AT_COMMIT_KEY)? == Some(head.0)
        && vcs.dirty_paths(folder).map_err(OverlayError::Vcs)?.is_empty())
}
