//! `sync_base`: the whole-tree sync of an index root that may be a base, folding what landed when it can.

use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::fold_in::fold_in;
use crate::overlay_error::OverlayError;
use index_project::{sync_project_with_store, ProjectIndexError};
use index_types::IndexOptions;
use index_data::IndexProgress;
use index_sync::SyncResult;
use ::repo_state::Vcs;
use ::search::search::corpus::SearchWriter;
use ::store::Store;
use ::watcher::ChangeSet;

/// Syncs the index root `root` into `store`. It folds first (`fold_in`, which syncs the paths that changed, or the whole
/// tree when one of them is a scope file or, on a resumed fold, the scope digest differs from the base's): a fold's
/// result is the answer. When there is nothing to fold (no fold under way and either HEAD is the base's commit, the
/// scope digest differs from the base's, or no path changed between the base's commit and HEAD and no uncommitted paths
/// now or held), no revision to fold from (among them a base whose last job did not finish:
/// `fold_start` answers `NoRevision` for a base with no fold under way whose completion is not `Complete`), or version
/// control cannot answer, it runs a whole-tree `sync_project_with_store` with git state on (`vcs`), which records the
/// commit and the scope digest so the next sync can fold; with no row to write on a complete index it is one unmarked write
/// (server spec rules 52 and 56). A store error from the fold is returned with no warnings.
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
        Ok(None) | Err(OverlayError::NoRevision | OverlayError::Vcs(_) | OverlayError::BaseMoving) => {}
        Err(OverlayError::Store(error)) => return Err(ProjectIndexError { error, warnings: Vec::new() }),
    }
    let changes = ChangeSet { added: Vec::new(), changed: Vec::new(), removed: Vec::new(), full_rescan: true };
    let whole = IndexOptions { git: Some(vcs), ..options.clone() };
    sync_project_with_store(root, store, search, &changes, &whole, progress, cancel)
}
