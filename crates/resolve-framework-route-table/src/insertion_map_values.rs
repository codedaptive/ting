//! `InsertionMap::values`.

use crate::insertion_map::InsertionMap;

impl<V> InsertionMap<V> {
    /// Every value, in insertion order.
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.entries.iter().map(|(_, v)| v)
    }
}
