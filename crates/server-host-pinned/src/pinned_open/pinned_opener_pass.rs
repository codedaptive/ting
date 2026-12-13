//! `PinnedOpener::pass` (fork 4fdda779 pinned-open.ts:103-113).

use super::PinnedOpener;
use std::sync::atomic::Ordering;
use std::sync::PoisonError;

impl PinnedOpener {
    /// One pass: open every pinned root that has an index and is not open and held, and return when it is done.
    /// Never fails: a root that cannot be opened is logged and the pass goes on. A call while a pass runs waits for
    /// THAT pass and returns without running another; after `stop` it returns at once.
    pub fn pass(&self) {
        if self.stopped.load(Ordering::SeqCst) {
            return;
        }
        let mut flight = self.flight.lock().unwrap_or_else(PoisonError::into_inner);
        if flight.running {
            let generation = flight.generation;
            flight.waiting += 1;
            while flight.running && flight.generation == generation {
                flight = self.done.wait(flight).unwrap_or_else(PoisonError::into_inner);
            }
            flight.waiting -= 1;
            return;
        }
        flight.running = true;
        drop(flight);
        let _end = PassEnd(self);
        self.run();
    }
}

/// Ends the running pass when dropped, whether it returned or unwound, as the fork's `.finally` clears `inFlight`
/// (pinned-open.ts:110): a pass that panics must not leave `running` set, or every later pass would wait forever.
struct PassEnd<'a>(&'a PinnedOpener);

impl Drop for PassEnd<'_> {
    fn drop(&mut self) {
        let mut flight = self.0.flight.lock().unwrap_or_else(PoisonError::into_inner);
        flight.running = false;
        flight.generation += 1;
        self.0.done.notify_all();
    }
}
