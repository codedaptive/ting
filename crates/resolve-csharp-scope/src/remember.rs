//! `remember`: one memo map's answer for a key, worked out once.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Mutex, PoisonError};

/// The value `map` holds for `key`, or `compute`'s, kept in `map`. The lock is not held while `compute` runs, so it
/// may ask the same map for another key (the directory walks recurse to the parent).
pub fn remember<K: Eq + Hash, V: Clone>(map: &Mutex<HashMap<K, V>>, key: K, compute: impl FnOnce() -> V) -> V {
    if let Some(known) = map.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return known.clone();
    }
    let value = compute();
    map.lock().unwrap_or_else(PoisonError::into_inner).insert(key, value.clone());
    value
}
