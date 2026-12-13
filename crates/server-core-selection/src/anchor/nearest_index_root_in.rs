//! The initialized index in a named data folder, for a request that carries its own `CCTING_DIR`.

use ::shared_paths::resolve_path;
use ::store::location::is_initialized_in;
use std::path::{Path, PathBuf};

/// The fork's `findNearestCodeGraphRoot`, for the data folder `folder` names (a request's raw `CCTING_DIR`,
/// never the server's own environment: unset or blank is the store's default folder (`.ccting`, or
/// `.ccting-wsl` for a fresh project on a Windows drive under WSL), and an invalid name is `.ccting`): checks
/// the starting directory, then each parent including the filesystem root. Only the owner's schema-aware
/// initialization probe admits an index; an empty data folder, interrupted schema-less database, or foreign file
/// does not capture the walk. Lexical normalization keeps symlink spellings and their ancestor chain, even with a
/// missing tail.
pub fn nearest_index_root_in(path: &Path, folder: Option<&str>) -> Option<PathBuf> {
    resolve_path(
        &std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
        path,
    )
    .ancestors()
    .find(|dir| is_initialized_in(dir, folder))
    .map(Path::to_path_buf)
}
