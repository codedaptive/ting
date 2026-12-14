//! `overlay_changes`: what an overlay must re-read or drop, relative to its base revision, from version control.

use std::collections::BTreeSet;
use std::path::Path;

use ccvcslib::{ChangeKind, Revision, Vcs, VcsError};
use watcher_bursts::ChangeSet;

/// The change set between `base` and the working copy at `folder`, taken from version control, never from a disk
/// walk (spec rule 11): the paths committed since `base` (`changed_between` from `base` to the current
/// revision) and the uncommitted ones (`dirty_paths`). Renames arrive split into a deletion and an addition, since
/// git runs with `--no-renames`. The paths whose scope differs from the base come from `scope_changes`, which
/// `sync_overlay` adds to this set.
///
/// `folder` must be the working copy root: `changed_between` answers root-relative paths and `dirty_paths`
/// folder-relative ones, and the two agree only at the root.
///
/// `holds` is the caller's probe of whether the working copy holds a path. A path it holds is `changed`; one it
/// does not hold is `removed` when the diff deleted it or it is uncommitted, and is otherwise left out: a sparse
/// folder's absent changed path is answered by the base, with no row and no tombstone (spec rule 3).
/// `added` is always empty and `full_rescan` false; `changed` and `removed` are sorted ascending without repeats.
///
/// Errors from the three questions are returned unchanged; they are asked in the order revision, changed_between,
/// dirty_paths, and the first error ends the call.
pub fn overlay_changes(
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    holds: &dyn Fn(&str) -> bool,
) -> Result<ChangeSet, VcsError> {
    let diff = vcs.changed_between(folder, base, &vcs.revision(folder)?)?;
    let dirty = vcs.dirty_paths(folder)?;
    let gone: BTreeSet<&str> = diff
        .iter()
        .filter(|c| c.kind == ChangeKind::Deleted)
        .map(|c| c.path.as_str())
        .chain(dirty.iter().map(String::as_str))
        .collect();
    let (changed, rest): (Vec<&str>, Vec<&str>) = diff
        .iter()
        .map(|c| c.path.as_str())
        .chain(gone.iter().copied())
        .collect::<BTreeSet<&str>>()
        .into_iter()
        .partition(|p| holds(p));
    Ok(ChangeSet {
        added: Vec::new(),
        changed: changed.into_iter().map(String::from).collect(),
        removed: rest.into_iter().filter(|p| gone.contains(p)).map(String::from).collect(),
        full_rescan: false,
    })
}
