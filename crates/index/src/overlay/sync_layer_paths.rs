use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::overlay_error::OverlayError;
use crate::project_index::sync_project_with_store_counted;
use crate::{IndexOptions, IndexProgress, SyncResult};
use ::search::search::corpus::SearchWriter;
use ::source_files::ScopeIgnore;
use ::store::Store;
use ::watcher::ChangeSet;

pub(super) fn sync_layer_paths(
    root: &Path,
    handle: &Store,
    changes: &ChangeSet,
    options: &IndexOptions,
    scope: &ScopeIgnore,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<(SyncResult, Option<SearchWriter>), OverlayError> {
    let mut search = None;
    let (result, _) = sync_project_with_store_counted(
        root,
        handle,
        &mut search,
        changes,
        options,
        Some(scope),
        progress,
        cancel,
    )
    .map_err(|error| OverlayError::Store(error.error))?;
    Ok((result, search))
}
