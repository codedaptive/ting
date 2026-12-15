//! `catch_up_overlay`: the writer's catch-up of a layer, building, finishing or rebuilding its overlay as needed,
//! against the revision its base claims (`base_claim`).

use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::base_claim::base_claim;
use crate::build_overlay::build_overlay;
use crate::finish_overlay::finish_overlay;
use crate::layer_count_changes::LAYER_COUNT_KEYS;
use crate::overlay_currency_of::OverlayCurrency;
use crate::overlay_currency_of::overlay_currency_of;
use crate::overlay_error::OverlayError;
use crate::overlay_build_key::LAYER_SCOPE_DIGEST_KEY;
use index_git::scope_digest;
use index_time::epoch_ms;
use index_types::{IndexOptions};
use index_data::IndexProgress;
use index_sync::SyncResult;
use ccvcslib::{Revision, Vcs};
use store_overlay::LayeredStore;
use graph_api::OverlayBase;
use store_handle::Store;

/// Brings the overlay at `overlay_path` over `base` up to date with the working copy at `folder`, and returns its
/// write handle (`LayeredStore::into_store`) with the sync it ran, if any.
///
/// First the base's claim is read (`base_claim`: its content revision, the pin, its commit, and whether a job is under
/// way on it). The claim is read before the overlay is opened or created because `LayeredStore::open` and
/// `LayeredStore::create` take `base` by value. A base with no settled revision is `OverlayError::BaseMoving`, with
/// nothing opened or written: the layer catches up once the base records a revision. Then: no overlay file is
/// `LayeredStore::create` and `build_overlay` against that commit, unless a job is under way on the base, which is
/// `OverlayError::BaseMoving` with nothing created. An existing one is opened and its `overlay_currency_of` decides.
/// `Marked` is finished (`finish_overlay`) at its same pin, whatever the base's incomplete mark. `Current` is returned
/// as is, with no sync and whatever the base's incomplete mark, only when `refresh` is not set and the layer's own
/// `LAYER_SCOPE_DIGEST_KEY` is recorded, not empty, and equal to `scope_digest` of `folder` now. Otherwise (`Stale`, or
/// `Current` needing a rebuild) the layer takes a new pin, so a job under way on the base is `OverlayError::BaseMoving`
/// with nothing written (server spec rule 56; the rebuild waits until the job finishes). Else the layer's job is begun
/// first (`LayeredStore::begin_index_job`, stamped `options.indexed_at` or the clock: the incomplete mark is the
/// rebuild's first write, rule 56, so a rebuild cut after the clear leaves the layer incomplete), then it is cleared
/// (`LayeredStore::clear_overlay_removing`, which also removes the layer's own not-indexed counts, so the merged read
/// answers the base's until the rebuild finishes) and built again (`build_overlay`, whose own begin repeats the mark
/// as an upsert). `refresh` asks for a rebuild, since one picks up working-copy edits the changed set no longer names
/// (a file reverted to the base's content); a layer with no digest reads as one whose scope changed, and a changed
/// digest means the scope files changed while nothing watched, so the rebuild walks the folder against the base (spec
/// rule 11, Scope files).
#[allow(clippy::too_many_arguments)] // the overlay, its base, the change source, refresh and sync's four: no natural grouping.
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
            OverlayCurrency::Current if !refresh && scope_unchanged(&layer, vcs, folder)? => {
                return Ok((layer.into_store(), None));
            }
            OverlayCurrency::Current | OverlayCurrency::Stale if claim.job_under_way => {
                return Err(OverlayError::BaseMoving);
            }
            OverlayCurrency::Current | OverlayCurrency::Stale => {
                layer.begin_index_job(options.indexed_at.unwrap_or_else(|| epoch_ms(std::time::SystemTime::now()))).map_err(OverlayError::Store)?;
                layer.clear_overlay_removing(LAYER_COUNT_KEYS).map_err(OverlayError::Store)?;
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

/// Whether `layer` itself recorded a scope digest (`LAYER_SCOPE_DIGEST_KEY`, read with `LayeredStore::own_metadata`:
/// the top layer's own value, never a base layer's, so a layer with none reads `None`) that is not empty and equals
/// `scope_digest` of `folder` now.
fn scope_unchanged(layer: &LayeredStore, vcs: &dyn Vcs, folder: &Path) -> Result<bool, OverlayError> {
    let recorded = layer.own_metadata(LAYER_SCOPE_DIGEST_KEY).map_err(OverlayError::Store)?;
    Ok(recorded.is_some_and(|digest| !digest.is_empty() && digest == scope_digest(vcs, folder)))
}
