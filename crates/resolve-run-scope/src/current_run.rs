//! `current_run`: the resolver run this thread is in.

use std::cell::Cell;

thread_local! {
    /// This thread's run id, set by `RunScope`; 0 when the thread is in no run.
    pub(crate) static RUN: Cell<u64> = const { Cell::new(0) };
}

/// The run this thread is resolving in, or `None` outside every `RunScope`.
pub(crate) fn current_run() -> Option<u64> {
    Some(RUN.get()).filter(|&run| run != 0)
}
