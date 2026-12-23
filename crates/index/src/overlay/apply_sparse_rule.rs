use std::collections::BTreeSet;

use super::sparse_membership::SparseMembership;
use ::watcher::ChangeSet;

pub(super) fn apply_sparse_rule(
    changes: ChangeSet,
    gone: &BTreeSet<String>,
    membership: &SparseMembership,
    on_disk: &dyn Fn(&str) -> bool,
) -> (ChangeSet, BTreeSet<String>) {
    let (changed, missing): (BTreeSet<String>, BTreeSet<String>) =
        changes.changed.into_iter().partition(|path| on_disk(path));
    let mut removed = BTreeSet::new();
    let mut left_out_missing = BTreeSet::new();
    for path in changes
        .removed
        .into_iter()
        .chain(missing)
        .filter(|path| !changed.contains(path))
    {
        let held_by_folder = membership.holds(&path);
        if gone.contains(&path) || held_by_folder == Some(true) {
            removed.insert(path);
        } else if held_by_folder == Some(false) {
            left_out_missing.insert(path);
        }
    }
    let changes = ChangeSet {
        changed: changed.into_iter().collect(),
        removed: removed.into_iter().collect(),
        ..changes
    };
    (changes, left_out_missing)
}
