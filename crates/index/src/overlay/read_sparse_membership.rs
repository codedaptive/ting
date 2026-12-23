use std::collections::HashSet;
use std::path::Path;

use super::folder_is_sparse::folder_is_sparse;
use super::folder_sparseness::FolderSparseness;
use super::sparse_membership::SparseMembership;
use ::repo_state::{left_out_paths, Vcs};

pub(super) fn read_sparse_membership(vcs: &dyn Vcs, folder: &Path) -> SparseMembership {
    let sparseness = folder_is_sparse(vcs, folder);
    let left_out = match sparseness {
        FolderSparseness::Sparse => left_out_paths(vcs, folder),
        FolderSparseness::Whole | FolderSparseness::Unknown => HashSet::new(),
    };
    if sparseness == FolderSparseness::Sparse && left_out.is_empty() {
        return SparseMembership { sparseness: FolderSparseness::Unknown, left_out };
    }
    SparseMembership { sparseness, left_out }
}
