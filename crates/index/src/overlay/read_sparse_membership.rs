use std::collections::HashSet;
use std::path::Path;

use super::folder_is_sparse::folder_is_sparse;
use super::folder_sparseness::FolderSparseness;
use super::sparse_membership::SparseMembership;
use ::repo_state::{read_left_out_paths, root_prefix, Vcs};

pub(super) fn read_sparse_membership<'a>(vcs: &'a dyn Vcs, folder: &Path) -> SparseMembership<'a> {
    let (sparseness, left_out, root) = match folder_is_sparse(vcs, folder) {
        FolderSparseness::Sparse => match read_left_out_paths(vcs, folder) {
            Some(set) => (FolderSparseness::Sparse, set, root_prefix(vcs, folder)),
            None => (FolderSparseness::Unknown, HashSet::new(), None),
        },
        sparseness => (sparseness, HashSet::new(), None),
    };
    SparseMembership {
        sparseness,
        left_out,
        sparse_leaves_out: Box::new(move |path| {
            let (top, prefix) = root.as_ref()?;
            vcs.sparse_leaves_out(top, &format!("{prefix}{path}")).ok()
        }),
    }
}
