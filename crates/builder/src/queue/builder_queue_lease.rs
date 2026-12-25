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
        self.lease_checked(runner)
    }
}
