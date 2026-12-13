//! `InsertionMap::get_or_default`.

use crate::insertion_map::InsertionMap;

impl<V: Default> InsertionMap<V> {
    /// The value under `key`, first appending a default one when the key is new.
    pub fn get_or_default(&mut self, key: &str) -> &mut V {
        let at = match self.entries.iter().position(|(k, _)| k == key) {
            Some(at) => at,
            None => {
                self.entries.push((key.to_string(), V::default()));
                self.entries.len() - 1
            }
        };
        &mut self.entries[at].1
    }
}
