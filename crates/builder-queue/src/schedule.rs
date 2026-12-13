use crate::job::QueuedJob;
use crate::queue::BuilderQueue;

impl BuilderQueue {
    /// The job to run now, which becomes the running job until `complete` or `fail` names it: the first waiting
    /// ready SYNC-class job, else COLD, else MAINTENANCE (`pick_next`). A job written to the file whose claim failed
    /// (`unclaimed`) is claimed first; a claim that fails again is left for the next lease. None while a job runs
    /// (one at a time, so one project's jobs never overlap), when nothing waiting is ready (`ready_at` says when a
    /// retry is), or once the queue is closed (`close`).
    pub fn lease(&mut self) -> Option<QueuedJob> {
        if self.closed {
            return None;
        }
        if self.unclaimed {
            // The flag stays set on an error, so the next lease tries the claim again.
            let _ = self.intake();
        }
        if self.running.is_some() {
            return None;
        }
        let index = pick_next(&self.waiting, self.clock.now_ms())?;
        let job = self.waiting.remove(index);
        self.running = Some(job.clone());
        Some(job)
    }
}

impl BuilderQueue {
    /// The queue clock's milliseconds from which a waiting job is ready (at or before now when one is ready
    /// already; later when every waiting job is a retry in its backoff), so a builder with nothing running knows
    /// how long to sleep before `lease`. A row written but not yet claimed is not counted until a lease claims it.
    /// None when nothing waits or the queue is closed (`close`).
    pub fn ready_at(&self) -> Option<u64> {
        if self.closed {
            return None;
        }
        self.waiting.iter().map(|job| job.not_before_ms).min()
    }
}

/// The index in `waiting` (enqueue order) of the job to lease at `now_ms`: first ready SYNC, else COLD, else
/// MAINTENANCE (SPEC items 10 and 16), FIFO inside each class. A retry still in backoff is skipped; none if no job is ready.
pub(crate) fn pick_next(waiting: &[QueuedJob], now_ms: u64) -> Option<usize> {
    let ready = |job: &QueuedJob| job.not_before_ms <= now_ms;
    waiting
        .iter()
        .position(|job| !job.kind.is_cold() && !job.kind.is_maintenance() && ready(job))
        .or_else(|| waiting.iter().position(|job| job.kind.is_cold() && ready(job)))
        .or_else(|| waiting.iter().position(|job| job.kind.is_maintenance() && ready(job)))
}
