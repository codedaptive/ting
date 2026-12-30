//! `BuilderQueue::close`: stop taking jobs at shutdown (4fdda779 queue.ts:149-156).

use super::BuilderQueue;

impl BuilderQueue {
    /// Stops the queue: from now on `enqueue` returns `Stopping`, `fail` writes no retry, and `lease` and
    /// `ready_at` return None. The running job can still complete or fail. Repeated closes have no further effect.
    ///
    /// Deviates from the fork, whose close drops its in-memory waiting jobs (4fdda779 queue.ts:151-153): Ting's
    /// waiting jobs are durable rows, so they stay in memory and in the queue file, and the next builder to open
    /// the file can lease them by readiness and priority, preserving FIFO within each ready class.
    pub fn close(&mut self) {
        self.closed = true;
    }
}
