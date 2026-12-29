use std::path::{Path, PathBuf};

use ::repo_state::{folder_watch_paths, read_folder_lineage, Vcs, VcsError};

pub(super) fn current_watch_paths(vcs: &dyn Vcs, folder: &Path) -> Result<Vec<PathBuf>, VcsError> {
    read_folder_lineage(vcs, folder).and_then(|lineage| folder_watch_paths(vcs, folder, &lineage))
}
