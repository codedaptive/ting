//! `walk_watch_tree`: find the folders to watch below a root.

use std::collections::HashSet;
use std::path::Path;

use super::event_filter::EventFilter;
use super::relative_path::relative_path;
use super::watch_tree::WatchTree;

/// The fork's `refreshWatchTree` walk: every folder in scope from `root`, following folder links as the fork's
/// indexer walk does, with each real folder visited once (a link cycle or two aliases of one folder cost one
/// walk). With `recursive` (one stream covers the root) only linked folders are `desired`, since a recursive stream
/// does not follow links; otherwise every folder is. Unreadable and vanished folders are skipped.
pub fn walk_watch_tree(root: &Path, filter: &EventFilter, recursive: bool) -> WatchTree {
    let mut tree = WatchTree::default();
    let mut visited = HashSet::new();
    let mut stack = vec![(root.to_path_buf(), false)];
    while let Some((dir, linked)) = stack.pop() {
        if filter.ignores_dir(&relative_path(root, &dir)) {
            continue;
        }
        let Ok(real) = std::fs::canonicalize(&dir) else { continue };
        if !visited.insert(real.clone()) {
            continue;
        }
        tree.dirs.insert(dir.clone(), real.clone());
        if !recursive || linked {
            tree.desired.push((dir.clone(), real));
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut children: Vec<_> = entries.flatten().collect();
        // Reverse name order onto the stack, so folders are visited in name order.
        children.sort_by_key(|e| std::cmp::Reverse(e.file_name()));
        for entry in children {
            let Ok(kind) = entry.file_type() else { continue };
            let child = entry.path();
            if kind.is_dir() {
                stack.push((child, false));
            } else if kind.is_symlink() && child.is_dir() {
                stack.push((child, true));
            }
        }
    }
    tree
}
