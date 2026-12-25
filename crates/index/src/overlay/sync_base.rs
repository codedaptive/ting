use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::fold_in::fold_in;
use super::overlay_error::OverlayError;
use crate::project_index::{sync_project_with_store, ProjectIndexError};
use crate::{IndexOptions, IndexProgress, SyncResult};
use ::repo_state::Vcs;
use ::search::search::corpus::SearchWriter;
use ::store::Store;
use ::watcher::ChangeSet;
pub fn sync_base(
    root: &Path,
    store: &Store,
    search: &mut Option<SearchWriter>,
    vcs: &dyn Vcs,
    options: &IndexOptions,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, ProjectIndexError> {
    match fold_in(root, store, vcs, options, search, progress, cancel) {
        Ok(Some(result)) => return Ok(result),
        Ok(None) | Err(OverlayError::NoRevision | OverlayError::Vcs(_)) => {}
        Err(OverlayError::Store(error)) => return Err(ProjectIndexError { error, warnings: Vec::new() }),
    }
    let changes = ChangeSet { added: Vec::new(), changed: Vec::new(), removed: Vec::new(), full_rescan: true };
    let whole = IndexOptions { git: Some(vcs), ..options.clone() };
    sync_project_with_store(root, store, search, &changes, &whole, progress, cancel)
}
