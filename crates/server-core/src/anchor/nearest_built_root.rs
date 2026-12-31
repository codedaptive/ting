use ::shared::git::resolve_path;
use std::path::{Path, PathBuf};

pub fn nearest_built_root(path: &Path, built: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    resolve_path(
        &std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
        path,
    )
    .ancestors()
    .find(|dir| built(dir))
    .map(Path::to_path_buf)
}
