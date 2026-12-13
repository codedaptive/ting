//! `OpenProjects::release_fenced_in`.

use super::open_projects_folder_key::folder_key;
use super::OpenProjects;
use ::shared::git::canonical_with_missing_tail;
use std::path::{Path, PathBuf};

impl OpenProjects {
    /// Lets go of the project at `root` (any spelling) in the data folder a request names (`folder`, keyed as
    /// `open_in` keys it) as `release_in` does, then runs `work` and returns its answer, opening none of that root
    /// and folder from before the release until `work` has returned: an `open_in` of them meanwhile waits, then
    /// opens. The root's rows in other folders, and other roots, open as usual. Two overlapping fences on one root
    /// and folder both hold. The fence lifts when `work` returns or panics. The server rebuilds or removes an
    /// index inside `work`, so no call reads it half-written or holds it open: for `uninit` spec rule 40 asks for
    /// this, for `index` it is the server's own choice, keeping a rebuild off a held index.
    pub fn release_fenced_in<T>(&self, root: &Path, folder: Option<&str>, work: impl FnOnce() -> T) -> T {
        let canonical = canonical_with_missing_tail(root);
        let key = folder_key(&canonical, folder);
        self.table.lock().unwrap_or_else(|e| e.into_inner()).fences.push((canonical.clone(), key.clone()));
        let _fence = Fence { projects: self, root: canonical, key };
        self.release_in(root, folder);
        work()
    }
}

/// One fence entry in the table, removed when this drops, waking the opens waiting on it.
struct Fence<'a> {
    projects: &'a OpenProjects,
    root: PathBuf,
    key: Option<String>,
}

impl Drop for Fence<'_> {
    fn drop(&mut self) {
        let mut table = self.projects.table.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = table.fences.iter().position(|(r, k)| *r == self.root && *k == self.key) {
            table.fences.remove(i);
        }
        self.projects.changed.notify_all();
    }
}
