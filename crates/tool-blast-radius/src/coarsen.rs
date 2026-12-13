//! `coarsen`: fold directory groups into their parents until few enough remain.

use super::parent_dir;

/// Directory groups the diff is folded to: roughly what a reviewer holds in their head.
pub(crate) const MAX_AREAS: usize = 5;

/// The fork's `coarsen` (blast.ts:568-582): folds the directory groups of `groups` (directory, paths; in
/// insertion order, as the fork's `Map` keeps them) into their parents until there are at most `max`.
///
/// The deepest group whose parent already exists goes first, into that parent; when no group has one, the
/// deepest group goes into a parent created for it, but never at the top level, since a single `(root)` area is
/// no grouping at all. Among groups of one depth the smaller goes first. A parent that exists keeps its place
/// and gains the paths at its end; a created one is added last.
pub(crate) fn coarsen(groups: &mut Vec<(String, Vec<String>)>, max: usize) {
    let depth_of = |dir: &str| dir.split('/').count();
    while groups.len() > max {
        let mut keys: Vec<(&str, usize)> = groups
            .iter()
            .map(|(k, paths)| (k.as_str(), paths.len()))
            .collect();
        keys.sort_by(|a, b| depth_of(b.0).cmp(&depth_of(a.0)).then(a.1.cmp(&b.1)));
        let has = |dir: &str| groups.iter().any(|(k, _)| k == dir);
        let pick = keys
            .iter()
            .find(|(k, _)| has(&parent_dir(k)) && !parent_dir(k).is_empty())
            .or_else(|| keys.iter().find(|(k, _)| !parent_dir(k).is_empty()))
            .map(|(k, _)| k.to_string());
        let Some(pick) = pick else { return };
        let parent = parent_dir(&pick);
        let Some(at) = groups.iter().position(|(k, _)| *k == pick) else {
            return;
        };
        let (_, paths) = groups.remove(at);
        match groups.iter_mut().find(|(k, _)| *k == parent) {
            Some((_, existing)) => existing.extend(paths),
            None => groups.push((parent, paths)),
        }
    }
}
