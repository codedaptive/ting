//! `InsertionMap::insert`.

use crate::insertion_map::InsertionMap;

impl<V> InsertionMap<V> {
    /// Stores `value` under `key`: a new key goes last; an existing one keeps its place and takes the new value, as
    /// JavaScript's `Map.set` does.
    pub fn insert(&mut self, key: String, value: V) {
        match self.entries.iter_mut().find(|(k, _)| *k == key) {
            Some(entry) => entry.1 = value,
            None => self.entries.push((key, value)),
        }
    }
}
