//! `build_overlay`: write an overlay of a working copy's changes over its base.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::overlay_error::OverlayError;
use crate::sync_overlay::sync_overlay;
use crate::overlay_build_key::{LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use index_time::epoch_ms;
use index_types::{IndexOptions};
use index_data::IndexProgress;
use index_sync::SyncResult;
use graph_data::status::INDEXED_AT_COMMIT_KEY;
use ccvcslib::{Revision, Vcs};
use ::store_schema::BASE_CONTENT_REVISION_KEY;
use store_overlay::LayeredStore;
use store_handle::Store;
use graph_data::StoreBatch;

/// Begins the overlay's job (`LayeredStore::begin_index_job`: its incomplete mark, server spec rule 56; like every
/// layered write it does not check the pin, so it can come first). On a new layer that is its first write; on a
/// rebuild `catch_up_overlay` has begun the job before clearing the layer, and this begin sets the same mark again
/// (an upsert). Then it pins `layer` to the base content revision `pin`, sets its `OVERLAY_BUILD_KEY` to "1" and
/// empties its `INDEXED_AT_COMMIT_KEY` and `LAYER_SCOPE_DIGEST_KEY`, all in one write before any row; turns it into its
/// write handle, and syncs into it the working copy's changes relative to `base` (the base's commit) with
/// `sync_overlay`, which finishes the job, clearing both marks and recording the layer's own commit and scope digest,
/// and its not-indexed counts only when `folder_is_sparse` says the folder holds the whole tree, once the sync
/// succeeds. The pin comes before any read because reads through the handle check it, and the sync reads before it
/// writes; the build mark lands with it so that a build that stops partway leaves a marked
/// overlay, which `catch_up_overlay` finishes before the stack answers. The empty commit shadows the base's in the
/// merged read, so while the build is under way the layer claims no revision and a layer above reads it as a moving
/// base, as a fold empties the base's claim before its first row. The metadata is stamped `options.indexed_at` or the
/// clock. Returns the handle and the sync's result.
#[allow(clippy::too_many_arguments)] // the layer, its pin, the change source and sync_paths' four: no natural grouping.
pub fn build_overlay(
    layer: LayeredStore,
    pin: u64,
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<(Store, SyncResult), OverlayError> {
    let updated_at = options.indexed_at.unwrap_or_else(|| epoch_ms(std::time::SystemTime::now()));
    layer.begin_index_job(updated_at).map_err(OverlayError::Store)?;
    layer
        .write_batch_with_metadata(
            &StoreBatch::default(),
            &[
                (BASE_CONTENT_REVISION_KEY, pin.to_string().as_str()),
                (OVERLAY_BUILD_KEY, "1"),
                (INDEXED_AT_COMMIT_KEY, ""),
                (LAYER_SCOPE_DIGEST_KEY, ""),
            ],
            updated_at,
        )
        .map_err(OverlayError::Store)?;
    let handle = layer.into_store();
    let result = sync_overlay(&handle, vcs, folder, base, options, progress, cancel)?;
    Ok((handle, result))
}
