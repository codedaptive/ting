use ::host_lock::writer::{rebuild_in_progress_in, RebuildInProgress};
use std::path::Path;

pub(super) fn rebuild_over_finished_index(root: &Path, folder: Option<&str>) -> bool {
    rebuild_in_progress_in(root, folder) == Some(RebuildInProgress::OverFinishedIndex)
}
