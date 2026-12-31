use std::collections::HashSet;

use super::{BuilderQueue, Runner};

impl BuilderQueue {
    pub(crate) fn pending_runners(&self, live: &HashSet<Runner>) -> Vec<Runner> {
        if self.closed {
            return Vec::new();
        }
        let mut seen = HashSet::new();
        self.waiting.iter()
            .filter_map(|job| self.runners.get(&job.id))
            .filter(|runner| !live.contains(*runner) && seen.insert(*runner))
            .cloned()
            .collect()
    }
}
