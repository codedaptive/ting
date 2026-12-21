use super::jobs_ahead::jobs_ahead;
use super::BuilderQueue;

impl BuilderQueue {
    pub fn jobs_ahead(&self, id: &str) -> Option<u32> {
        jobs_ahead(&self.waiting, &self.running, &self.runners, self.layer_jobs, id)
    }
}
