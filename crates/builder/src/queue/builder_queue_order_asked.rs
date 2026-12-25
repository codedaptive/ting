use std::collections::HashSet;

use super::ask_first::ask_first;
use super::BuilderQueue;

impl BuilderQueue {
    pub(super) fn order_asked(&mut self) {
        let queued: HashSet<&str> = self.waiting.iter().chain(&self.running).map(|job| job.id.as_str()).collect();
        self.queued_at.retain(|id, _| queued.contains(id.as_str()));
        let asking = &self.asking;
        ask_first(&mut self.waiting, &mut self.asked, &self.queued_at, &self.bases, &self.graph_needs, |job| {
            asking.contains_key(&(job.root.clone(), job.folder.clone()))
        });
    }
}
