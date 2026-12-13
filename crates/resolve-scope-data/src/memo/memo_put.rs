//! `Memo::put`.

use super::memo::Memo;

impl<V: Clone> Memo<V> {
    /// Caches `value` under `key` and returns it.
    pub fn put(&self, key: String, value: V) -> V {
        if let Ok(mut map) = self.map.lock() {
            map.insert(key, value.clone());
        }
        value
    }
}
