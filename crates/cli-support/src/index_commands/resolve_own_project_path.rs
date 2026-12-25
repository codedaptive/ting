use ::shared::git::{canonical_path, resolve_path};
use std::path::{Path, PathBuf};

pub fn resolve_own_project_path(path: Option<&str>, cwd: &Path) -> PathBuf {
    canonical_path(&resolve_path(cwd, Path::new(path.filter(|p| !p.is_empty()).unwrap_or("."))))
}
