use super::pick_next::pick_next;
use super::{BuilderQueue, QueuedJob, Runner};

impl BuilderQueue {

    pub fn lease(&mut self, runner: Runner) -> Option<QueuedJob> {
        if self.closed {
            return None;
        }
        if self.unclaimed {

            let _ = self.intake();
        }
        if self.running.iter().any(|job| Runner::of(job) == runner) {
            return None;
        }
        let index = pick_next(&self.waiting, &self.running, runner, self.clock.now_ms())?;
        let job = self.waiting.remove(index);
        self.running.push(job.clone());
        Some(job)
    }
}
