use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::{sync_project_with_store_counted, ProjectIndexError};
use ::store::Store;
use ::watcher::ChangeSet;
use crate::IndexOptions;
use crate::IndexProgress;
use crate::SyncResult;
use ::search::search::corpus::SearchWriter;

pub fn sync_project_with_store(
    root: &Path,
    store: &Store,
    search: &mut Option<SearchWriter>,
    changes: &ChangeSet,
    options: &IndexOptions<'_>,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, ProjectIndexError> {
    sync_project_with_store_counted(root, store, search, changes, options, None, progress, cancel)
        .map(|(result, _)| result)
}
