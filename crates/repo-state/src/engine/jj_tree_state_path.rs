use std::path::{Path, PathBuf};

pub(super) fn jj_tree_state_path(top: &Path) -> PathBuf {
    top.join(".jj/working_copy/tree_state")
}
