//! `Memo::get`.

use super::memo::Memo;

impl<V: Clone> Memo<V> {
    /// The cached value for `key`.
    pub fn get(&self, key: &str) -> Option<V> {
        self.map.lock().ok()?.get(key).cloned()
    }
}
