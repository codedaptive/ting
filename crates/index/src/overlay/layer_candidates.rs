use std::collections::BTreeSet;

use super::sparse_membership::SparseMembership;
use ::watcher::ChangeSet;

pub(super) fn layer_candidates(
    changes: ChangeSet,
    base_dirty: Vec<String>,
    scoped: Vec<String>,
    committed: &BTreeSet<String>,
    membership: &SparseMembership<'_>,
    on_disk: &dyn Fn(&str) -> bool,
) -> ChangeSet {
    let mut changed: BTreeSet<String> = changes
        .changed
        .into_iter()
        .chain(scoped)
        .filter(|path| committed.contains(path) || membership.holds(path) != Some(false))
        .collect();
    let mut removed: BTreeSet<String> = changes.removed.into_iter()
        .filter(|path| committed.contains(path) || membership.holds(path) != Some(false))
        .collect();
    for path in base_dirty {
        let held = membership.holds(&path);
        if held == Some(false) {
            continue;
        }
        if on_disk(&path) {
            changed.insert(path);
        } else if held == Some(true) {
            removed.insert(path);
        }
    }
    changed.extend(committed.difference(&removed).cloned());
    ChangeSet {
        changed: changed.into_iter().collect(),
        removed: removed.into_iter().collect(),
        ..changes
    }
}
