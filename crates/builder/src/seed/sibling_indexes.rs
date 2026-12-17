use std::path::Path;

use repo_state::{GitWorktreeEntry, SiblingIndex};

use super::is_finished_index;

pub fn sibling_indexes(
    entries: &[GitWorktreeEntry],
    rebuild_held: &dyn Fn(&Path) -> bool,
    folder: Option<&str>,
) -> Vec<SiblingIndex> {
    entries
        .iter()
        .map(|entry| SiblingIndex {
            worktree: entry.path.clone(),
            commit: entry.head.clone(),
            indexed: !rebuild_held(&entry.path) && is_finished_index(&entry.path, folder),
        })
        .collect()
}
