//! `PoolClock`: the clock `run_watched_pool` measures its budgets on.

use std::time::Duration;

/// Where `run_watched_pool`'s time comes from: `SystemClock` in a build, a virtual clock in a test, so a test can
/// reach an item's late and abandonment times without waiting for them.
pub trait PoolClock: Send + Sync {
    /// Time since the clock's own start. Workers stamp an item's start with it; budgets are measured on it.
    fn now(&self) -> Duration;
    /// The pool is about to wait up to `d` for a change. `true`: this clock moved itself forward by `d` and the
    /// pool does not wait (a test's virtual clock); `false`: the pool waits on its condvar for real, up to `d`.
    fn skip(&self, d: Duration) -> bool;
}

/// Check elapsed time and whether waits are handled by the clock or the caller.
#[cfg(feature = "contracts")]
pub mod contracts;
