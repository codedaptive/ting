//! Whether, and which kind of, index build owns a project's index in a request's data folder.

use super::{is_rebuild_in_progress_in, RebuildInProgress};
use ::store_location::{database_path_in, is_initialized_in};
use ::store_handle::Store;
use std::path::Path;

/// The build another live process runs on `project_root`'s index in the data folder `folder` names (a raw
/// `CCTING_DIR` as a request carries it; None is the store's default folder), read from the rebuild lock once
/// (`is_rebuild_in_progress_in`); None when no other process holds it. With the lock held, a folder whose database
/// is not initialized, or whose write count is 0 (no index job has finished on it, spec rule 52), is the root's
/// first build (spec rule 39, `FirstBuild`); a count above 0 is `OverFinishedIndex`. A database that cannot be
/// opened or whose count cannot be read is `OverFinishedIndex` too, so the command answers from the index as it
/// would without the lock.
pub fn rebuild_in_progress_in(project_root: &Path, folder: Option<&str>) -> Option<RebuildInProgress> {
    if !is_rebuild_in_progress_in(project_root, folder) {
        return None;
    }
    if !is_initialized_in(project_root, folder) {
        return Some(RebuildInProgress::FirstBuild);
    }
    let count = Store::open_reader(&database_path_in(project_root, folder)).and_then(|store| store.write_count());
    Some(match count {
        Ok(0) => RebuildInProgress::FirstBuild,
        _ => RebuildInProgress::OverFinishedIndex,
    })
}
