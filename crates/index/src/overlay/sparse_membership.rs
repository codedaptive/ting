use std::collections::HashSet;

use super::folder_sparseness::FolderSparseness;

pub(super) struct SparseMembership {
    pub(super) sparseness: FolderSparseness,
    pub(super) left_out: HashSet<String>,
}

impl SparseMembership {
    pub(super) fn holds(&self, path: &str) -> Option<bool> {
        match self.sparseness {
            FolderSparseness::Whole => Some(true),
            FolderSparseness::Sparse => Some(!self.left_out.contains(path)),
            FolderSparseness::Unknown => None,
        }
    }
}
