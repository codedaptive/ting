//! `PoolSlot`: one `run_watched_pool` thread, as the pool sees it.

use std::time::Duration;

#[derive(Default)]
pub(super) struct PoolSlot {
    /// The item the thread is running and when it took it on the pool's clock (the budget's clock starts there, as
    /// the fork's starts at `dispatch`); `None` between items.
    pub(super) running: Option<(usize, Duration)>,
    /// The pool stopped waiting for the thread's item: the thread drops its result and ends, a panic in it is not
    /// raised again, and nobody joins it.
    pub(super) abandoned: bool,
}
