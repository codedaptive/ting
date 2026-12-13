//! `WatchedPool`: the state `run_watched_pool` shares with its threads.

use std::sync::{Arc, Condvar, Mutex};

use crate::watched_state::WatchedState;
use crate::pool_clock::PoolClock;

pub(super) struct WatchedPool<T> {
    pub(super) state: Mutex<WatchedState<T>>,
    /// Signalled when the window moves or the pool stops: threads waiting to take an item wait on it.
    pub(super) room: Condvar,
    /// Signalled when a thread takes an item, ends one, or panics: the calling thread waits on it.
    pub(super) changed: Condvar,
    /// Items in all.
    pub(super) count: usize,
    /// At least one.
    pub(super) window: usize,
    /// Every time in the pool: when a thread took its item, and how long until a budget runs out.
    pub(super) clock: Arc<dyn PoolClock>,
}
