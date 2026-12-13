//! `LowerPathIndex`: the fork's `lowerToOriginal` map, the lowercased view of the indexed paths.

use std::collections::HashMap;

/// Indexed paths by lowercased path, in first-insertion order. On a case-colliding pair the last spelling wins and
/// keeps the first one's place, as a JavaScript `Map` does.
pub(super) struct LowerPathIndex {
    /// (lowercased, original) pairs in order.
    pub(super) entries: Vec<(String, String)>,
    /// Lowercased path to its place in `entries`.
    pub(super) by_lower: HashMap<String, usize>,
}

impl LowerPathIndex {
    /// The lowercased view of `paths`.
    pub(super) fn new(paths: &[String]) -> LowerPathIndex {
        let mut entries: Vec<(String, String)> = Vec::with_capacity(paths.len());
        let mut by_lower: HashMap<String, usize> = HashMap::with_capacity(paths.len());
        for p in paths {
            let lower = p.to_lowercase();
            match by_lower.get(&lower) {
                Some(&i) => entries[i].1 = p.clone(),
                None => {
                    by_lower.insert(lower.clone(), entries.len());
                    entries.push((lower, p.clone()));
                }
            }
        }
        LowerPathIndex { entries, by_lower }
    }
}
