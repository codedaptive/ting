use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::path_judgment::PathJudgment;
use super::sync_paths_judged_counted::sync_paths_judged_counted;
use ::store::Store;
use ::store::StoreError;
use ::watcher::ChangeSet;
use crate::IndexOptions;
use crate::IndexProgress;
use ::search::SearchSink;
use crate::SyncResult;

#[allow(clippy::too_many_arguments)]
pub fn sync_paths_judged(
    root: &Path,
    store: &Store,
    changes: &ChangeSet,
    options: &IndexOptions,
    in_scope: &dyn Fn(&str) -> bool,
    search: &mut dyn SearchSink,
    progress: &mut dyn FnMut(&IndexProgress),
    cancel: Option<&AtomicBool>,
) -> Result<SyncResult, StoreError> {
    let judge = |path: &str, _: bool| Some(PathJudgment::InScope(in_scope(path)));
    sync_paths_judged_counted(root, store, changes, options, &judge, search, progress, cancel).map(|(result, _)| result)
}
