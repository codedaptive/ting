use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::layer_base_commit_key::LAYER_BASE_COMMIT_KEY;
use super::overlay_error::OverlayError;
use super::sync_overlay::sync_overlay;
use super::{LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use crate::{now_ms, IndexOptions, IndexProgress, SyncResult, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{Revision, Vcs};
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::store::schema::BASE_CONTENT_REVISION_KEY;
use ::store::{LayeredStore, Store, StoreBatch};

#[allow(clippy::too_many_arguments)]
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
                (LAYER_BASE_COMMIT_KEY, ""),
                (LAYER_SCOPE_DIGEST_KEY, ""),
                (SYNTHESIS_PENDING_KEY, "0"),
            ],
            updated_at,
        )
        .map_err(OverlayError::Store)?;
    let handle = layer.into_store();
    let result = sync_overlay(&handle, vcs, folder, base, options, progress, cancel, false)?;
    Ok((handle, result))
}
