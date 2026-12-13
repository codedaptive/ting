//! Where a navigation command starts looking for its index.

use ::shared_paths::resolve_path;
use std::path::{Path, PathBuf};

/// `path` (the `--path` option, or `cycles`' positional) resolved against `cwd`, or `cwd` itself when `path` is
/// absent or empty, normalised lexically without touching the disk. The command's index is the nearest one at or
/// above it, and the not-initialized text names it.
pub fn nav_start(path: Option<&str>, cwd: &Path) -> PathBuf {
    resolve_path(cwd, Path::new(path.filter(|path| !path.is_empty()).unwrap_or(".")))
}
