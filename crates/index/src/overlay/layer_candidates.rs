use std::collections::BTreeSet;

use super::folder_sparseness::FolderSparseness;
use ::watcher::ChangeSet;

pub(super) fn layer_candidates(
    changes: ChangeSet,
    base_dirty: Vec<String>,
    scoped: Vec<String>,
    sparseness: FolderSparseness,
    holds: &dyn Fn(&str) -> bool,
) -> ChangeSet {
    let mut changed: BTreeSet<String> = changes.changed.into_iter().chain(scoped).collect();
    let mut removed: BTreeSet<String> = changes.removed.into_iter().collect();
    for path in base_dirty {
        if holds(&path) {
            changed.insert(path);
        } else if sparseness == FolderSparseness::Whole {
            removed.insert(path);
        }
    }
    ChangeSet {
        changed: changed.into_iter().collect(),
        removed: removed.into_iter().collect(),
        ..changes
    }
}
