//! `InsertionMap::iter`.

use crate::insertion_map::InsertionMap;

impl<V> InsertionMap<V> {
    /// Every key and value, in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &V)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v))
    }
}
