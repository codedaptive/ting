use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::{sync_paths, IndexOptions, NoSearchSink};
use ::store::{Store, StoreError};
use ::watcher::ChangeSet;

pub(super) fn write_moved_rows(
    copy: &Store,
    tree: &Path,
    paths: Vec<String>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<bool, StoreError> {
    if paths.is_empty() {
        return Ok(true);
    }
    let changes = ChangeSet { changed: paths, ..ChangeSet::default() };
    let options = IndexOptions { job_step: true, git: None, resolve: false, ..options.clone() };
    let result = sync_paths(tree, copy, &changes, &options, None, &mut NoSearchSink, &mut |_| {}, cancel)?;
    Ok(result.success && !result.cancelled)
}
