//! `finish_overlay`: finish an overlay build that stopped partway, before the stack answers.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::overlay_error::OverlayError;
use crate::sync_overlay::sync_overlay;
use crate::overlay_build_key::OVERLAY_BUILD_KEY;
use index_types::IndexOptions;
use index_data::IndexProgress;
use index_sync::SyncResult;
use ccvcslib::{Revision, Vcs};
use store_handle::Store;

/// Finishes the build of the overlay behind `handle` when its `OVERLAY_BUILD_KEY` reads "1": runs the build's sync
/// again (`sync_overlay`, with the same `vcs`, `folder` and `base` as `build_overlay`) and returns its result. Files
/// the stopped build already wrote match and read as unchanged; the rest are written, and the mark is cleared and the
/// layer's commit, scope digest and not-indexed counts recorded once the sync succeeds (counts only when
/// `folder_is_sparse` says the folder holds the whole tree; removed when it says sparse; left when it cannot tell).
/// `None`, with nothing written, when no build is under way.
///
/// `catch_up_overlay` calls it on a marked overlay, and through it the builder's open and sync of a layer root, so
/// that a build that stopped partway is finished before the stack answers (spec rule 11: a stack is brought up to
/// date before it answers, and never answers from mixed revisions). The handle's reads check the pin, so an overlay
/// whose base has moved on is `OverlayError::Store` with `StoreError::StaleLayer`, for the caller's catch-up to handle.
pub fn finish_overlay(
    handle: &Store,
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<Option<SyncResult>, OverlayError> {
    if handle.metadata(OVERLAY_BUILD_KEY).map_err(OverlayError::Store)?.as_deref() != Some("1") {
        return Ok(None);
    }
    sync_overlay(handle, vcs, folder, base, options, progress, cancel).map(Some)
}
