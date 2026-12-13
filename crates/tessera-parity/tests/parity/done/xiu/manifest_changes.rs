//! What changed between two of done-11.sh's digest manifests.
use std::collections::BTreeMap;

/// The paths `after` adds, the paths whose hash it changes and the paths it drops, each in path order, comparing two
/// manifests of `shasum` lines (`<hash>  <path>`, or `<hash> *<path>` in binary mode). Lines with no space are
/// skipped.
pub fn manifest_changes(before: &str, after: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let (before, after) = (hashes(before), hashes(after));
    let added = after.keys().filter(|path| !before.contains_key(*path)).map(|path| path.to_string()).collect();
    let changed = after
        .iter()
        .filter(|(path, hash)| before.get(*path).is_some_and(|old| old != *hash))
        .map(|(path, _)| path.to_string())
        .collect();
    let removed = before.keys().filter(|path| !after.contains_key(*path)).map(|path| path.to_string()).collect();
    (added, changed, removed)
}

fn hashes(manifest: &str) -> BTreeMap<&str, &str> {
    manifest
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(hash, path)| (path.trim_start_matches([' ', '*']), hash))
        .collect()
}
