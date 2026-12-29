use std::collections::HashSet;
use std::path::Path;

use ::index::overlay::{folder_is_sparse, FolderSparseness};
use ::repo_state::{read_left_out_paths, Vcs};

pub(super) fn paths_to_reconcile(vcs: &dyn Vcs, root: &Path, recorded: Vec<String>) -> Option<Vec<String>> {
    let uncommitted = vcs.dirty_paths(root).ok()?;
    let left_out = match folder_is_sparse(vcs, root) {
        FolderSparseness::Whole => HashSet::new(),
        FolderSparseness::Sparse | FolderSparseness::Unknown => read_left_out_paths(vcs, root)?,
    };
    Some(uncommitted.into_iter().chain(recorded).filter(|path| !left_out.contains(path)).collect())
}
