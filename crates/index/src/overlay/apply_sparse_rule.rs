use std::collections::BTreeSet;

use super::sparse_membership::SparseMembership;
use ::watcher::ChangeSet;

pub(super) fn apply_sparse_rule(
    changes: ChangeSet,
    gone: &BTreeSet<String>,
    committed: &BTreeSet<String>,
    membership: &SparseMembership<'_>,
    on_disk: &dyn Fn(&str) -> bool,
) -> (ChangeSet, BTreeSet<String>) {
    let mut changed: BTreeSet<String> = changes.changed.iter().chain(&changes.removed)
        .filter(|p| committed.contains(*p)).cloned().collect();
    let mut left_out = BTreeSet::new();
    let mut missing = changes.removed;
    for path in changes.changed.into_iter().filter(|p| !committed.contains(p)) {
        match membership.holds(&path) {
            Some(false) => {
                left_out.insert(path);
            }
            _ if on_disk(&path) => {
                changed.insert(path);
            }
            _ => missing.push(path),
        }
    }
    let mut removed = BTreeSet::new();
    for path in missing {
        if changed.contains(&path) || left_out.contains(&path) {
            continue;
        }
        let held_by_folder = membership.holds(&path);
        if gone.contains(&path) || held_by_folder == Some(true) {
            removed.insert(path);
        } else if held_by_folder == Some(false) {
            left_out.insert(path);
        }
    }
    let changes = ChangeSet {
        changed: changed.into_iter().collect(),
        removed: removed.into_iter().collect(),
        ..changes
    };
    (changes, left_out)
}
