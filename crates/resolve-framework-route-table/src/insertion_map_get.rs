//! `InsertionMap::get`.

use crate::insertion_map::InsertionMap;

impl<V> InsertionMap<V> {
    /// The value stored under `key`.
    pub fn get(&self, key: &str) -> Option<&V> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}
