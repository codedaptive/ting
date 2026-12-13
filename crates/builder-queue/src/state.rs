use crate::error::BuilderQueueError;
use crate::job::QueuedJob;
use crate::queue::BuilderQueue;

impl BuilderQueue {
    /// The first job `matches` picks among the running job, then the waiting ones in enqueue order; `None` when it
    /// picks none.
    pub fn find_queued(&self, matches: impl Fn(&QueuedJob) -> bool) -> Option<&QueuedJob> {
        self.running.iter().chain(&self.waiting).find(|job| matches(job))
    }
}

impl BuilderQueue {
    /// The first job `matches` picks among the waiting ones, in enqueue order, never the running job; `None` when
    /// it picks none.
    pub fn find_waiting(&self, matches: impl Fn(&QueuedJob) -> bool) -> Option<&QueuedJob> {
        self.waiting.iter().find(|job| matches(job))
    }
}

impl BuilderQueue {
    /// The running job and the waiting ones in class order: SYNC, COLD, MAINTENANCE, each first in first out
    /// (the fork's `runningJob` and `waiting`, with the jobs themselves rather than counts).
    pub fn state(&self) -> QueueState {
        let (maintenance, ordinary): (Vec<_>, Vec<_>) =
            self.waiting.iter().cloned().partition(|job| job.kind.is_maintenance());
        let (cold, sync): (Vec<_>, Vec<_>) = ordinary.into_iter().partition(|job| job.kind.is_cold());
        QueueState { running: self.running.clone(), waiting: sync.into_iter().chain(cold).chain(maintenance).collect() }
    }
}

/// The job running now and the jobs waiting in class order (SYNC, COLD, MAINTENANCE), first in first out inside
/// each; a retry still in its backoff is listed where its class puts it, though leasing skips it until ready.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueueState {
    pub running: Option<QueuedJob>,
    pub waiting: Vec<QueuedJob>,
}

impl BuilderQueue {
    /// Stops the queue: from now on `enqueue` returns `Stopping`, `fail` writes no retry, and `lease` and
    /// `ready_at` return None. The running job can still complete or fail. Repeated closes have no further effect.
    ///
    /// Deviates from the fork, whose close drops its in-memory waiting jobs (4fdda779 queue.ts:151-153): Tessera's
    /// waiting jobs are durable rows, so they stay in memory and in the queue file, and the next builder to open
    /// the file can lease them by readiness and priority, preserving FIFO within each ready class.
    pub fn close(&mut self) {
        self.closed = true;
    }
}

impl BuilderQueue {
    /// The seam for removing finished rows. It is a no-op because QueueKit's `purge_completed` is not wired in yet:
    /// it returns 0, deletes nothing and touches no Kit table, so done rows accumulate. The maintenance
    /// window's first step and `BuilderClient::clean_up_queue` both call it.
    pub fn clean_up(&mut self) -> Result<usize, BuilderQueueError> {
        #[cfg(feature = "test-support")]
        {
            self.clean_ups += 1;
            if let Some(error) = self.clean_up_error.clone() {
                return Err(error);
            }
        }
        Ok(0)
    }
}
