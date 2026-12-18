use ::shared::git::canonical_path;
use std::path::{Path, PathBuf};

pub fn real_path(path: &Path) -> std::io::Result<PathBuf> {
    std::fs::canonicalize(path).map(|real| canonical_path(&real))
}
