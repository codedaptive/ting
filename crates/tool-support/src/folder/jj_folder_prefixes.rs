use std::path::Path;

use super::jj_sparse_prefixes;

pub(crate) fn jj_folder_prefixes(root: &Path) -> Option<Vec<String>> {
    std::fs::read(root.join(".jj/working_copy/tree_state"))
        .ok()
        .and_then(|bytes| jj_sparse_prefixes(&bytes))
        .filter(|prefixes| !prefixes.is_empty() && !prefixes.iter().any(String::is_empty))
}
