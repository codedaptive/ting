use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::{sync_paths_judged, IndexOptions, NoSearchSink};
use ::store::{Store, StoreError};
use ::watcher::ChangeSet;

pub(super) fn write_moved_rows(
    copy: &Store,
    tree: &Path,
    in_scope: &BTreeSet<String>,
    paths: Vec<String>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<bool, StoreError> {
    if paths.is_empty() {
        return Ok(true);
    }
    let changes = ChangeSet { changed: paths, ..ChangeSet::default() };
    let options = IndexOptions { job_step: true, git: None, resolve: false, ..options.clone() };
    let result = sync_paths_judged(
        tree,
        copy,
        &changes,
        &options,
        &|path| in_scope.contains(path),
        &mut NoSearchSink,
        &mut |_| {},
        cancel,
    )?;
    Ok(result.success && !result.cancelled)
}
