use std::collections::HashSet;
use std::path::Path;

use super::folder_is_sparse::folder_is_sparse;
use super::folder_sparseness::FolderSparseness;
use super::sparse_membership::SparseMembership;
use ::repo_state::{read_left_out_paths, root_prefix, Vcs};

pub(super) fn read_sparse_membership<'a>(vcs: &'a dyn Vcs, folder: &Path) -> SparseMembership<'a> {
    let mut sparseness = folder_is_sparse(vcs, folder);
    let (left_out, root) = match sparseness {
        FolderSparseness::Sparse => match read_left_out_paths(vcs, folder) {
            Some(set) => (set, root_prefix(vcs, folder)),
            None => (HashSet::new(), None),
        },
        FolderSparseness::Whole | FolderSparseness::Unknown => (HashSet::new(), None),
    };
    if sparseness == FolderSparseness::Sparse && left_out.is_empty() {
        sparseness = FolderSparseness::Unknown;
    }
    SparseMembership {
        sparseness,
        left_out,
        sparse_leaves_out: Box::new(move |path| {
            let (top, prefix) = root.as_ref()?;
            vcs.sparse_leaves_out(top, &format!("{prefix}{path}")).ok()
        }),
    }
}
