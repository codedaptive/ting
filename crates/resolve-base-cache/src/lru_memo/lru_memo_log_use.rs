//! `LruMemo::log_use`.

use super::lru_memo::LruMemo;
use std::sync::Arc;

impl<V> LruMemo<V> {
    /// Appends a use of `key` at `stamp` to the recency log. Past `2 * capacity + 16` lines the log is rebuilt from
    /// the live entries in stamp order: the stale lines go, and the eviction order stays the same.
    pub(super) fn log_use(&mut self, stamp: u64, key: Arc<str>) {
        self.log.push_back((stamp, key));
        if self.log.len() <= 2 * self.capacity + 16 {
            return;
        }
        let mut live: Vec<(u64, Arc<str>)> =
            self.entries.values().map(|slot| (slot.stamp, Arc::clone(&slot.key))).collect();
        live.sort_unstable_by_key(|(stamp, _)| *stamp);
        self.log = live.into();
    }
}
