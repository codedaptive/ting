use super::levels_in_layered_checkout::levels_in_layered_checkout;
use ::host_lock::writer::{rebuild_in_progress_in, RebuildInProgress};
use std::path::{Path, PathBuf};

pub(super) fn first_build_root(
    start: &Path,
    start_is_root: bool,
    folder: Option<&str>,
    built: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let first_build =
        |dir: &Path| rebuild_in_progress_in(dir, folder, || built(dir)) == Some(RebuildInProgress::FirstBuild);
    if start_is_root {
        return first_build(start).then(|| start.to_path_buf());
    }
    for dir in start.ancestors().take(levels_in_layered_checkout(start)) {
        if first_build(dir) {
            return Some(dir.to_path_buf());
        }
        if built(dir) {
            return None;
        }
    }
    None
}
