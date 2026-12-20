use ::host_lock::writer::{is_rebuild_in_progress_in, REBUILD_LOCK_FILE};
use ::store::location::{index_dir_in, is_initialized_in};
use std::path::{Path, PathBuf};

pub(super) fn owed_rebuild_root(start: &Path, start_is_root: bool, folder: Option<&str>) -> Option<PathBuf> {
    for dir in start.ancestors().take(if start_is_root { 1 } else { usize::MAX }) {
        if is_initialized_in(dir, folder) {
            return None;
        }
        if index_dir_in(dir, folder).join(REBUILD_LOCK_FILE).is_file() && !is_rebuild_in_progress_in(dir, folder) {
            return Some(dir.to_path_buf());
        }
    }
    None
}
