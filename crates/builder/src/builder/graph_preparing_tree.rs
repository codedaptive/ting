use std::path::{Path, PathBuf};

pub(super) fn graph_preparing_tree(preparing: &Path) -> PathBuf {
    let mut tree = preparing.as_os_str().to_owned();
    tree.push(".tree");
    PathBuf::from(tree)
}
