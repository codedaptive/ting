use super::rebuild_kind_in_progress::rebuild_kind_in_progress;
use ::host_lock::writer::rebuild_in_progress_in;
use std::path::Path;

pub(super) fn rebuild_over_finished_index(root: &Path, folder: Option<&str>, built: impl FnOnce() -> bool) -> bool {
    rebuild_kind_in_progress(rebuild_in_progress_in(root, folder, built))
}
