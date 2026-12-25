use std::collections::{BTreeMap, BTreeSet};

use ::store::layer_file::HeldPath;

pub(super) fn paths_to_bring(
    commit: &BTreeMap<String, String>,
    parent: &BTreeMap<String, String>,
    held: &[HeldPath],
    tombstones: &[String],
) -> BTreeSet<String> {
    let held: BTreeMap<&str, Option<&str>> =
        held.iter().map(|entry| (entry.path.as_str(), entry.blob_id.as_deref())).collect();
    let tombstoned: BTreeSet<&str> = tombstones.iter().map(String::as_str).collect();
    let named: BTreeSet<&str> = commit
        .keys()
        .chain(parent.keys())
        .map(String::as_str)
        .chain(held.keys().copied())
        .chain(tombstoned.iter().copied())
        .collect();
    named
        .into_iter()
        .filter(|path| {
            let now = commit.get(*path).map(String::as_str);
            match held.get(path) {
                Some(Some(blob)) => now != Some(*blob),
                Some(None) => true,
                None if tombstoned.contains(path) => now.is_some(),
                None => now != parent.get(*path).map(String::as_str),
            }
        })
        .map(str::to_string)
        .collect()
}
