use super::cold_builds_ahead::cold_builds_ahead;
use super::BuilderQueue;

impl BuilderQueue {
    pub fn cold_builds_ahead(&self, id: &str) -> Option<u32> {
        cold_builds_ahead(&self.waiting, &self.runners, id)
    }
}
