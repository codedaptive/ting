//! `UniquePaths::insert`: add a path once.

use crate::unique_paths::UniquePaths;

impl UniquePaths {
    /// Adds `path` at the end unless it is already there.
    pub fn insert(&mut self, path: String) {
        if self.seen.insert(path.clone()) {
            self.order.push(path);
        }
    }
}
