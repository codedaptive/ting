use std::path::Path;

use super::lexical_path_within_root::lexical_path_within_root;

pub(crate) fn disk_entry_exists(root: &Path, path: &str) -> bool {
    lexical_path_within_root(root, path).is_some_and(|p| p.exists())
}
