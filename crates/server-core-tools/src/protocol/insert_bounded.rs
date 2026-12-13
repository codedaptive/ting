//! Insert into a lifecycle guidance map without retaining an unbounded number of requested paths.

use std::collections::HashMap;
use std::hash::Hash;

/// Clears at 256 entries before inserting, even when `key` already exists.
/// The fork bounds these advisory maps by clearing rather than tracking an eviction order.
pub fn insert_bounded<K: Eq + Hash, V>(map: &mut HashMap<K, V>, key: K, value: V) {
    if map.len() >= 256 {
        map.clear();
    }
    map.insert(key, value);
}
