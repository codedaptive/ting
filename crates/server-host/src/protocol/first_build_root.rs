use ::host_lock::writer::{rebuild_in_progress_in, RebuildInProgress};
use std::path::{Path, PathBuf};

pub(super) fn first_build_root(
    start: &Path,
    levels: usize,
    folder: Option<&str>,
    built: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let first_build =
        |dir: &Path| rebuild_in_progress_in(dir, folder, || built(dir)) == Some(RebuildInProgress::FirstBuild);
    for dir in start.ancestors().take(levels) {
        if first_build(dir) {
            return Some(dir.to_path_buf());
        }
        if built(dir) {
            return None;
        }
    }
    None
}
