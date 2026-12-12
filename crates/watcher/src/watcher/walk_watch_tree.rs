//! `walk_watch_tree`: find the folders to watch below a root.

use ::shared::git::canonical_path;
use std::collections::HashSet;
use std::path::Path;

use super::event_filter::EventFilter;
use super::relative_path::relative_path;
use super::watch_tree::WatchTree;

pub(super) fn walk_watch_tree(root: &Path, filter: &EventFilter, recursive: bool) -> WatchTree {
    let mut tree = WatchTree::default();
    let mut visited = HashSet::new();
    let mut stack = vec![(root.to_path_buf(), false)];
    while let Some((dir, linked)) = stack.pop() {
        if filter.ignores_dir(&relative_path(root, &dir)) {
            continue;
        }
        let Ok(_) = std::fs::canonicalize(&dir) else { continue };
        let real = canonical_path(&dir);
        if !visited.insert(real.clone()) {
            continue;
        }
        tree.dirs.insert(dir.clone(), real.clone());
        if !recursive || linked {
            tree.desired.push((dir.clone(), real));
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut children: Vec<_> = entries.flatten().collect();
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
