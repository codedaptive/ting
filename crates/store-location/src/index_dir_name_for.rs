//! `index_dir_name_for`: the data directory name for one project (the fork's `codeGraphDirNameFor`).

use std::path::Path;

use super::configured_index_dir_name::configured_index_dir_name;
use super::database_filename::DATABASE_FILENAME;
use graph_data::DEFAULT_INDEX_DIR;
use store_kit::WSL_INDEX_DIR;

/// The data directory name for the project at `project_root`. It is `configured_index_dir_name(configured)` unless
/// `CCTING_DIR` is unset or blank and the project is on a Windows drive under WSL, where Windows-native
/// Ting opens `.ccting` in the same tree and the two must not share it (issue #995). There:
///
/// 1. `.ccting-wsl/` exists: it. Once WSL has its own index it keeps it, even after Windows builds a
///    `.ccting` beside it.
/// 2. `.ccting/ccting.db` exists: `.ccting`. An index already in `.ccting` is kept rather
///    than silently rebuilt somewhere else.
/// 3. Neither: `.ccting-wsl`, keeping the fresh WSL index separate from Windows' default directory.
///
/// `on_wsl_windows_drive` is asked only when `configured` is `None`, empty or blank.
pub(super) fn index_dir_name_for(
    project_root: &Path,
    configured: Option<&str>,
    on_wsl_windows_drive: impl FnOnce() -> bool,
) -> String {
    let set = configured.is_some_and(|raw| !raw.trim().is_empty());
    if set || !on_wsl_windows_drive() {
        return configured_index_dir_name(configured);
    }
    if project_root.join(WSL_INDEX_DIR).is_dir() {
        return WSL_INDEX_DIR.to_string();
    }
    if project_root.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME).exists() {
        return DEFAULT_INDEX_DIR.to_string();
    }
    WSL_INDEX_DIR.to_string()
}
