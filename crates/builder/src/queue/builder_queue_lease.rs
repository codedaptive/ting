use std::path::Path;

use super::{classify_jobs, BuilderQueue, QueuedJob, Runner};

impl BuilderQueue {
    pub fn lease(&mut self, runner: &Runner) -> Option<QueuedJob> {
        if self.closed {
            return None;
        }
        let pending = self.unclassified();
        let dir = self.path.parent().unwrap_or(Path::new("")).to_owned();
        self.record_runners(classify_jobs(&dir, pending));
        let mut blocked = self.bases_to_check(runner);
        blocked.retain(|(root, folder)| !crate::build_finished(&dir, Path::new(root), folder.as_deref()));
        self.lease_checked(runner, &blocked)
    }
}
