use std::path::{Path, PathBuf};

use super::FolderLineage;
use crate::{Vcs, VcsError};

pub fn folder_watch_paths(
    vcs: &dyn Vcs,
    dir: &Path,
    lineage: &FolderLineage,
) -> Result<Vec<PathBuf>, VcsError> {
    match lineage {
        FolderLineage::Flat => Ok(Vec::new()),
        FolderLineage::Layers(layers) if layers.len() >= 2 => vcs.lineage_watch_paths(dir),
        FolderLineage::Unborn | FolderLineage::Layers(_) => vcs.head_watch_paths(dir),
    }
}
