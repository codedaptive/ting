use std::collections::BTreeMap;
use super::remaining::remaining;

pub(super) fn merged_hidden_values<K: Ord + Copy>(
    order: &[K],
    base: Vec<(K, usize)>,
    hidden: &BTreeMap<K, i64>,
    overlay: Vec<(K, usize)>,
) -> Vec<(K, usize)> {
    let mut counts = BTreeMap::new();
    for (key, count) in base {
        *counts.entry(key).or_default() += count;
    }
    for (&key, &removed) in hidden {
        let count = counts.entry(key).or_default();
        *count = remaining(*count, removed);
    }
    for (key, count) in overlay {
        *counts.entry(key).or_default() += count;
    }
    order.iter().filter_map(|&key| {
        let count = counts.get(&key).copied()?;
        (count > 0).then_some((key, count))
    }).collect()
}
