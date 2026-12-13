//! `InsertionMap::is_empty`.

use crate::insertion_map::InsertionMap;

impl<V> InsertionMap<V> {
    /// True when the map holds no entry.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
