//! Upward index resolution for commands that adopt an initialized ancestor.

use server_core_projects::DiskRoots;
use ::project_roots::nearest_index_root;
use ::shared_paths::resolve_path;
use std::path::{Path, PathBuf};

/// Resolves a path against `cwd`, adopting the nearest schema-bearing index if one exists.
/// Init and explicit full-index paths bypass this walk: they name exactly the project to operate on.
pub fn resolve_project_path(path: Option<&str>, cwd: &Path) -> PathBuf {
    let absolute = resolve_path(cwd, Path::new(path.filter(|p| !p.is_empty()).unwrap_or(".")));
    nearest_index_root(&DiskRoots, &absolute).unwrap_or(absolute)
}
