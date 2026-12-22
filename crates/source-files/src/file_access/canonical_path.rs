use std::path::{Path, PathBuf};

use ::shared::FileSource;

pub(crate) fn canonical_path(files: &dyn FileSource, path: &Path) -> Option<PathBuf> {
    files.canonicalize(path).ok()
}
