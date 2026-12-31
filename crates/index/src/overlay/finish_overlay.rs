use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::overlay_error::OverlayError;
use super::sync_overlay::sync_overlay;
use super::OVERLAY_BUILD_KEY;
use crate::{IndexOptions, IndexProgress, SyncResult};
use ::repo_state::{Revision, Vcs};
use ::store::Store;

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
    sync_overlay(handle, vcs, folder, base, options, progress, cancel, true).map(Some)
}
