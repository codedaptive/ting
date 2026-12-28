use std::path::Path;

use super::jj_sparse_prefixes::jj_sparse_prefixes;
use super::jj_tree_state_path::jj_tree_state_path;

pub(super) fn jj_working_copy_prefixes(top: &Path) -> Option<Vec<String>> {
    jj_sparse_prefixes(&std::fs::read(jj_tree_state_path(top)).ok()?)
}
