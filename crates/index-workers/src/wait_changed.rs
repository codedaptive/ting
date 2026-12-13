//! `wait_changed`: the calling thread's wait for a change in `run_watched_pool`'s threads.

use std::sync::{MutexGuard, PoisonError};
use std::time::Duration;

use crate::watched_pool::WatchedPool;
use crate::watched_state::WatchedState;

/// Waits on `pool.changed` with the lock `s` until a thread signals it, or until `left` of the pool's clock time has
/// passed when it is `Some`; returns the lock held again. A timed wait first offers `left` to the clock: a clock
/// that skips it (a test's virtual clock) has moved forward by `left`, and the lock is returned without waiting.
pub(super) fn wait_changed<'a, T>(
    pool: &'a WatchedPool<T>,
    s: MutexGuard<'a, WatchedState<T>>,
    left: Option<Duration>,
) -> MutexGuard<'a, WatchedState<T>> {
    match left {
        Some(left) if pool.clock.skip(left) => s,
        Some(left) => pool.changed.wait_timeout(s, left).unwrap_or_else(PoisonError::into_inner).0,
        None => pool.changed.wait(s).unwrap_or_else(PoisonError::into_inner),
    }
}
