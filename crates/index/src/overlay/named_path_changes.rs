use std::collections::BTreeSet;

use ::watcher::ChangeSet;

pub(super) fn named_path_changes(
    named: &[String],
    previous: &[String],
    dirty: &[String],
    on_disk: &dyn Fn(&str) -> bool,
) -> (ChangeSet, Vec<String>) {
    let named: BTreeSet<_> = named.iter().collect();
    let kept: BTreeSet<_> = previous
        .iter()
        .filter(|path| !named.contains(path))
        .chain(dirty.iter().filter(|path| named.contains(path)))
        .collect();
    let (changed, removed) = named.into_iter().cloned().partition(|path| on_disk(path));
    let changes = ChangeSet {
        changed,
        removed,
        ..ChangeSet::default()
    };
    (changes, kept.into_iter().cloned().collect())
}
