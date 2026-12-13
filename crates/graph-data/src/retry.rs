use std::collections::{BTreeMap, BTreeSet};

/// Select row ids from tail, whole-name and member groups before reopening any rows.
/// Ordinary tails and members share a limit. Whole names and module tails each count separately.
pub fn retryable_ids(
    groups: &[BTreeMap<String, Vec<i64>>; 3],
    per_name_ceiling: usize,
    per_module_ceiling: usize,
) -> BTreeSet<i64> {
    let mut ids = BTreeSet::new();
    for (lookup, by_key) in groups.iter().enumerate() {
        for (key, candidates) in by_key {
            let module_tail = lookup == 0 && key.starts_with("module:");
            let population = if lookup == 1 || module_tail {
                candidates.len()
            } else {
                groups[0].get(key).map_or(0, Vec::len).saturating_add(groups[2].get(key).map_or(0, Vec::len))
            };
            let ceiling = if module_tail { per_module_ceiling } else { per_name_ceiling };
            if population <= ceiling {
                ids.extend(candidates);
            }
        }
    }
    ids
}

/// Accept ASCII identifiers with underscores or dollar signs and no leading digit.
pub fn receiver_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic() || b"_$".contains(&b))
        && bytes.all(|b| b.is_ascii_alphanumeric() || b"_$".contains(&b))
}
