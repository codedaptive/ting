//! `WatchState::refresh_tree`: bring the folder watches in line with the tree on disk.

use std::path::PathBuf;

use watcher_scope::walk_watch_tree;
use super::watch_state::WatchState;

impl WatchState {
    /// The fork's `refreshWatchTree`: walks the scope again, closes the watches whose folder left it or whose link
    /// now leads elsewhere, and adds watches for the new ones.
    pub(super) fn refresh_tree(&mut self) {
        if self.stopped {
            return;
        }
        let tree = walk_watch_tree(&self.root, &self.filter, self.recursive);
        self.known_dirs = tree.dirs;
        let stale: Vec<PathBuf> = self
            .watched
            .iter()
            .filter(|(dir, real)| !tree.desired.iter().any(|(d, r)| d == *dir && r == *real))
            .map(|(dir, _)| dir.clone())
            .collect();
        for dir in stale {
            self.unwatch_dir(&dir);
        }
        for (dir, real) in &tree.desired {
            self.watch_dir(dir, real);
        }
    }
}
