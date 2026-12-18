use std::path::Path;

use super::{base_unfinished, classify_jobs, BuilderQueue, QueuedJob, Runner};

impl BuilderQueue {
    pub fn lease(&mut self, runner: &Runner) -> Option<QueuedJob> {
        if self.closed {
            return None;
        }
        let pending = self.unclassified();
        self.record_runners(classify_jobs(self.path.parent().unwrap_or(Path::new("")), pending));
        let mut blocked = self.bases_to_check(runner);
        blocked.retain(base_unfinished);
        self.lease_checked(runner, &blocked)
    }
}
