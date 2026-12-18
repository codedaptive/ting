use std::collections::BTreeSet;

use super::folder_sparseness::FolderSparseness;
use ::watcher::ChangeSet;

pub(super) fn apply_sparse_rule(
    changes: ChangeSet,
    gone: &BTreeSet<String>,
    sparseness: FolderSparseness,
    on_disk: &dyn Fn(&str) -> bool,
) -> ChangeSet {
    let (changed, missing): (BTreeSet<String>, BTreeSet<String>) =
        changes.changed.into_iter().partition(|path| on_disk(path));
    let removed: BTreeSet<String> = changes
        .removed
        .into_iter()
        .chain(missing)
        .filter(|path| !changed.contains(path))
        .filter(|path| sparseness == FolderSparseness::Whole || gone.contains(path))
        .collect();
    ChangeSet {
        changed: changed.into_iter().collect(),
        removed: removed.into_iter().collect(),
        ..changes
    }
}
