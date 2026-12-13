//! `is_always_ignored`: paths the watcher drops whatever the ignore rules say.

use super::is_in_data_folder::is_in_data_folder;

/// Inside `.git/` at any depth, or inside an index data folder for the index kept in `folder`
/// (`is_in_data_folder`: `folder` itself when a plain name, `.ccting`, every `.ccting-*` sibling, `.codegraph` and
/// every `.codegraph-*` sibling, such as a `.ccting-wsl` another environment made in the same tree, so no watcher
/// watches another index's writes).
pub(super) fn is_always_ignored(rel: &str, folder: &str) -> bool {
    rel.split('/').any(|part| part == ".git") || is_in_data_folder(rel, folder)
}
