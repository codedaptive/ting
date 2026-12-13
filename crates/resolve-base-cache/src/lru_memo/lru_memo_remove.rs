//! `LruMemo::remove`.

use super::lru_memo::LruMemo;

impl<V> LruMemo<V> {
    /// Forgets the answer remembered for `key`, if any. Its log lines go stale and eviction skips them.
    pub fn remove(&mut self, key: &str) {
        self.entries.remove(key);
    }
}
