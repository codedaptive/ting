use super::lexical_path_within_root::lexical_path_within_root;
use ::shared::FileSource;
use std::path::Path;

pub(crate) fn source_entry_exists(source: &dyn FileSource, root: &Path, path: &str) -> bool {
    lexical_path_within_root(root, path).is_some_and(|path| source.exists(&path))
}
