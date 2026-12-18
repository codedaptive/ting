//! `build_overlay`: write an overlay of a working copy's changes over its base.
//!
//! Proven by the tests `zit_overlay_build_writes_only_the_changed_files` and
//! `zit_overlay_build_stopped_partway_is_finished_by_finish_overlay` (crates/tessera/tests/sync/overlay_engine.rs), and
//! `zit_scope_layer_edit_rebuilds_the_merged_view` and `zit_scope_layer_empty_digest_rebuilds_once`
//! (crates/tessera/tests/sync/layer_scope_catch_up.rs), and `zit_catch_up_overlay_cancel_keeps_marks_until_completed`
//! (crates/tessera/tests/sync/overlay_wire.rs).

use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::overlay_error::OverlayError;
use super::sync_overlay::sync_overlay;
use super::{LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use crate::{now_ms, IndexOptions, IndexProgress, SyncResult, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{Revision, Vcs};
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::store::schema::BASE_CONTENT_REVISION_KEY;
use ::store::{LayeredStore, Store, StoreBatch};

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
    let updated_at = options.indexed_at.unwrap_or_else(now_ms);
    layer.begin_index_job(updated_at).map_err(OverlayError::Store)?;
    layer
        .write_batch_with_metadata(
            &StoreBatch::default(),
            &[
                (BASE_CONTENT_REVISION_KEY, pin.to_string().as_str()),
                (OVERLAY_BUILD_KEY, "1"),
                (INDEXED_AT_COMMIT_KEY, ""),
                (LAYER_SCOPE_DIGEST_KEY, ""),
                (SYNTHESIS_PENDING_KEY, "0"),
            ],
            updated_at,
        )
        .map_err(OverlayError::Store)?;
    let handle = layer.into_store();
    let result = sync_overlay(&handle, vcs, folder, base, options, progress, cancel)?;
    Ok((handle, result))
}
