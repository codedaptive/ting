//! `PinnedOpener::stop` (fork 4fdda779 pinned-open.ts:93-101).

use super::PinnedOpener;
use std::sync::atomic::Ordering;

impl PinnedOpener {
    /// After this, no pass starts another open and no new pass runs: the engine is closing. It stops a pass from
    /// STARTING an open only: an open already waiting on the builder's `ensure` may still complete, and a call to
    /// `pass` returns at once without waiting for it.
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
    }
}
