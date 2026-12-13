//! `has_git_or_index_part`: whether a listed path lies in `.git` or an index folder, which discovery never enters.

use crate::is_index_folder::is_index_folder;

/// True when a `/`-separated `path` has a whole part that is `.git` or an index folder, `folder` naming the CLI's
/// index folder as in `is_index_folder`.
pub fn has_git_or_index_part(path: &str, folder: &str) -> bool {
    path.split('/').any(|part| skip_folder(part, folder))
}

/// Skip Git metadata and index folders before entering a directory.
pub fn skip_folder(name: &str, folder: &str) -> bool {
    name == ".git" || is_index_folder(name, folder)
}
