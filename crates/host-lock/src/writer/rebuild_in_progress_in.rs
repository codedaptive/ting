use super::{is_rebuild_in_progress_in, rebuild_kind_of_count, RebuildInProgress};
use ::store::location::{database_path_in, is_initialized_in};
use ::store::Store;
use std::path::Path;

pub fn rebuild_in_progress_in(project_root: &Path, folder: Option<&str>) -> Option<RebuildInProgress> {
    if !is_rebuild_in_progress_in(project_root, folder) {
        return None;
    }
    if !is_initialized_in(project_root, folder) {
        return Some(RebuildInProgress::FirstBuild);
    }
    let count = Store::open_status_reader(&database_path_in(project_root, folder)).and_then(|store| store.write_count());
    Some(rebuild_kind_of_count(count, ::store::StoreError::is_busy))
}
