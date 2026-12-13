//! `WatchedState`: what `run_watched_pool`'s threads share, behind its lock.

use std::collections::BTreeMap;

use crate::pool_slot::PoolSlot;

pub(super) struct WatchedState<T> {
    /// The next item a thread takes.
    pub(super) next: usize,
    /// Items handed over (or abandoned) so far; a thread takes item `next` only while `next < delivered + window`.
    pub(super) delivered: usize,
    /// No thread takes another item.
    pub(super) stop: bool,
    /// Results waiting for their turn.
    pub(super) ready: BTreeMap<usize, T>,
    /// Items whose result came in since the calling thread last looked, for its `arrived` reports.
    pub(super) fresh: Vec<usize>,
    /// One per thread started, in start order.
    pub(super) slots: Vec<PoolSlot>,
}
