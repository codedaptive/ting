use super::levels_in_layered_checkout;
use ::shared::git::resolve_path;
use ::store::location::is_initialized_in;
use std::path::{Path, PathBuf};

pub fn nearest_index_root_in(path: &Path, folder: Option<&str>) -> Option<PathBuf> {
    let start = resolve_path(
        &std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
        path,
    );
    start
        .ancestors()
        .take(levels_in_layered_checkout(&start))
        .find(|dir| is_initialized_in(dir, folder))
        .map(Path::to_path_buf)
}
