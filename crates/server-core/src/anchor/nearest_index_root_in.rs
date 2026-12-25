use super::nearest_built_root;
use ::store::location::is_initialized_in;
use std::path::{Path, PathBuf};

pub fn nearest_index_root_in(path: &Path, folder: Option<&str>) -> Option<PathBuf> {
    nearest_built_root(path, &|dir| is_initialized_in(dir, folder))
}
