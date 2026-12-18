use std::path::Path;

use ::shared::git::canonical_path;

use super::{BuilderQueue, QueuedJob};

impl BuilderQueue {
    pub fn hold_also_root(&mut self, id: &str, root: &str) -> bool {
        let Some(index) = self.running.iter().position(|job| job.id == id) else {
            return false;
        };
        let root = canonical_path(Path::new(root)).to_string_lossy().into_owned();
        let holds = |job: &QueuedJob| job.root == root || job.also_roots.contains(&root);
        let owner = &self.running[index];
        if self.running.iter().any(|job| job.id != id && job.folder == owner.folder && holds(job)) {
            return false;
        }
        if !holds(owner) {
            self.running[index].also_roots.push(root);
        }
        true
    }
}
