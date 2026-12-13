//! A string-keyed map that iterates in insertion order, as the fork's JavaScript `Map` does
//! (frameworks/expo-router.ts:547,607).

/// Entries in the order their keys were first inserted. Lookups are linear: a route table holds one entry per page or
/// app root, so it stays small.
#[derive(Debug, Clone)]
pub struct InsertionMap<V> {
    pub entries: Vec<(String, V)>,
}
