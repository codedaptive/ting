use std::collections::HashSet;

use super::ask_first::ask_first;
use super::BuilderQueue;

impl BuilderQueue {
    pub(super) fn order_asked(&mut self) {
        let queued: HashSet<&str> = self.waiting.iter().chain(&self.running).map(|job| job.id.as_str()).collect();
        self.queued_at.retain(|id, _| queued.contains(id.as_str()));
        let previous = self.asked.clone();
        let asking = &self.asking;
        ask_first(&mut self.waiting, &mut self.asked, &self.queued_at, &self.bases, |job| {
            asking.contains_key(&(job.root.clone(), job.folder.clone()))
        });
        for id in previous.symmetric_difference(&self.asked) {
            self.persist_asked(id);
        }
    }
}
