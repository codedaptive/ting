use std::path::{Path, PathBuf};

use ::shared::FileSource;

use super::path_within_root::contained_path;

pub fn path_within_root_in(files: &dyn FileSource, root: &Path, file_path: &str) -> Option<PathBuf> {
    contained_path(root, file_path, |path| files.canonicalize(path).ok())
}
