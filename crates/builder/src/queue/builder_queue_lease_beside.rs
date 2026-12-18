use super::pick_next::pick_next;
use super::{BuilderQueue, QueuedJob, Runner};

impl BuilderQueue {
    pub fn lease_beside(
        &mut self,
        runner: Runner,
        admit: impl FnOnce(usize) -> bool,
    ) -> Option<QueuedJob> {
        if self.closed {
            return None;
        }
        if self.unclaimed {
            let _ = self.intake();
        }
        let index = pick_next(&self.waiting, &self.running, runner, self.clock.now_ms())?;
        let running = self.running.iter().filter(|job| Runner::of(job) == runner).count();
        if running > 0 && (runner != Runner::Main || !self.waiting[index].kind.is_cold() || !admit(running)) {
            return None;
        }
        let job = self.waiting.remove(index);
        self.running.push(job.clone());
        Some(job)
    }
}
