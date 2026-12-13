//! `pick_nearest_indexed_sibling`: which sibling worktree a new worktree's index is copied from.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use super::{CommitDistance, SiblingIndex};

/// SPEC item 12, the fork's `pickFromEntries`: of the other worktrees with a complete index, the one whose commit is
/// fewest commits from `own_root`'s. A distance that cannot be computed (either commit unknown) sorts after every
/// computable one; ties go to the path, in plain byte order, so the choice is deterministic. `None` when no other
/// worktree is indexed. Paths are compared as given: pass the canonical spellings `list_git_worktrees` reports.
pub fn pick_nearest_indexed_sibling(
    own_root: &Path,
    siblings: &[SiblingIndex],
    distance: &dyn CommitDistance,
) -> Option<PathBuf> {
    let own_commit = siblings.iter().find(|s| s.worktree == own_root).and_then(|s| s.commit.as_deref());
    let mut scored: Vec<(&Path, Option<u64>)> = siblings
        .iter()
        .filter(|s| s.indexed && s.worktree != own_root)
        .map(|s| {
            let d = match (own_commit, s.commit.as_deref()) {
                (Some(own), Some(theirs)) => distance.distance(own, theirs),
                _ => None,
            };
            (s.worktree.as_path(), d)
        })
        .collect();
    scored.sort_by(|(pa, da), (pb, db)| match (da, db) {
        (Some(x), Some(y)) if x != y => x.cmp(y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        _ => pa.as_os_str().cmp(pb.as_os_str()),
    });
    scored.first().map(|(p, _)| p.to_path_buf())
}
