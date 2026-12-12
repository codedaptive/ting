use super::BuilderQueue;

impl BuilderQueue {
    pub fn is_idle(&self) -> bool {
        self.running.is_none() && self.waiting.is_empty() && !self.unclaimed
    }
}
