use std::collections::{BTreeMap, BTreeSet};

use ::repo_state::path_stays_inside;
use ::store::layer_file::HeldPath;

pub(super) fn paths_to_bring(
    commit: &BTreeMap<String, String>,
    parent: &BTreeMap<String, String>,
    held: &[HeldPath],
    tombstones: &[String],
    place_moved: &dyn Fn(&str) -> bool,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let held: BTreeMap<&str, Option<&str>> =
        held.iter().map(|entry| (entry.path.as_str(), entry.blob_id.as_deref())).collect();
    let tombstoned: BTreeSet<&str> = tombstones.iter().map(String::as_str).collect();
    let named: BTreeSet<&str> = commit
        .keys()
        .chain(parent.keys())
        .map(String::as_str)
        .chain(held.keys().copied())
        .chain(tombstoned.iter().copied())
        .filter(|path| path_stays_inside(path))
        .collect();
    let differs = |path: &str| {
        let now = commit.get(path).map(String::as_str);
        match held.get(path) {
            Some(Some(blob)) => now != Some(*blob),
            Some(None) => true,
            None if tombstoned.contains(path) => now.is_some(),
            None => now != parent.get(path).map(String::as_str),
        }
    };
    named
        .into_iter()
        .filter(|path| differs(*path) || place_moved(*path))
        .map(str::to_string)
        .partition(|path: &String| commit.get(path) == parent.get(path) && !place_moved(path.as_str()))
}
