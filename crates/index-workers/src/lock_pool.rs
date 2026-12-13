//! `lock_pool`: take `run_watched_pool`'s lock.

use std::sync::{MutexGuard, PoisonError};

use crate::watched_pool::WatchedPool;
use crate::watched_state::WatchedState;

/// The pool's state, locked. A poisoned lock is taken as it is: no thread panics while holding it, and a panic in
/// an item is reported through the thread's join.
pub(super) fn lock_pool<T>(pool: &WatchedPool<T>) -> MutexGuard<'_, WatchedState<T>> {
    pool.state.lock().unwrap_or_else(PoisonError::into_inner)
}
