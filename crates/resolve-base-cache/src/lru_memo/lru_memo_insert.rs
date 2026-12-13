//! `LruMemo::insert`.

use super::lru_memo::LruMemo;

impl<V> LruMemo<V> {
    /// Remembers `value` for `key` as the most recently used entry, replacing an earlier answer; when that makes the
    /// memo hold more than its capacity, the least recently used entry goes. A capacity of 0 keeps nothing.
    pub fn insert(&mut self, key: &str, value: V) {
        self.insert_evicting(key, value);
    }
}
