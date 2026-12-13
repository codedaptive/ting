//! `LruMemo::get`.

use super::lru_memo::LruMemo;
use std::sync::Arc;

impl<V: Clone> LruMemo<V> {
    /// A copy of the answer remembered for `key`, which becomes the most recently used entry; `None` when none is.
    pub fn get(&mut self, key: &str) -> Option<V> {
        let slot = self.entries.get_mut(key)?;
        self.clock += 1;
        slot.stamp = self.clock;
        let value = slot.value.clone();
        let key = Arc::clone(&slot.key);
        self.log_use(self.clock, key);
        Some(value)
    }
}
