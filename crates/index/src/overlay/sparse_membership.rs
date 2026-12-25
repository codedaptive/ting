use std::collections::HashSet;

use super::folder_sparseness::FolderSparseness;

pub(super) struct SparseMembership<'a> {
    pub(super) sparseness: FolderSparseness,
    pub(super) left_out: HashSet<String>,
    pub(super) sparse_leaves_out: Box<dyn Fn(&str) -> Option<bool> + 'a>,
}

impl SparseMembership<'_> {
    pub(super) fn holds(&self, path: &str) -> Option<bool> {
        match self.sparseness {
            FolderSparseness::Whole => Some(true),
            FolderSparseness::Sparse if self.left_out.contains(path) => Some(false),
            FolderSparseness::Sparse => Some((self.sparse_leaves_out)(path) != Some(true)),
            FolderSparseness::Unknown => (self.sparse_leaves_out)(path).map(|excluded| !excluded),
        }
    }
}
