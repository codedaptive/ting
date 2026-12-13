//! `changed_files`: the files a diff touched, read through the version-control seam (fork diff.ts `changedFiles`,
//! :147-195).

use std::path::Path;

use ::ccvcslib::{ChangeKind, Changes, ChangesSince, Vcs};

use crate::{apply_hunks, ChangeStatus, ChangedFile, ChangedSet};

/// The basis of a diff of the working tree against `HEAD`, and of the empty set when `HEAD` has no parent to
/// compare with.
const WORKING_TREE: &str = "working tree vs HEAD";

/// The files changed in the working copy at `root`, or `None` when no diff can be read.
///
/// With `base`: everything since the merge base of `base` and `HEAD`, uncommitted edits included. A `base` that
/// starts with `-` is refused before any call, so it can never read as an option.
///
/// Without `base`: the working tree against `HEAD`; when that is clean, `HEAD`'s own commit (`HEAD~1...HEAD`), even
/// when it changed nothing; when `HEAD` has no readable parent, the empty set against `HEAD`.
pub fn changed_files(vcs: &dyn Vcs, root: &Path, base: Option<&str>) -> Option<ChangedSet> {
    match base {
        Some(base) => against_base(vcs, root, base),
        None => against_head(vcs, root),
    }
}

fn against_base(vcs: &dyn Vcs, root: &Path, base: &str) -> Option<ChangedSet> {
    if base.starts_with('-') {
        return None;
    }
    let merge_base = vcs.common_ancestor(root, base).ok()??;
    let changes = vcs.changes(root, &ChangesSince::Revision(merge_base)).ok()??;
    let basis = if vcs.tracked_changes(root).ok()? {
        format!("{base}...HEAD plus uncommitted changes")
    } else {
        format!("{base}...HEAD")
    };
    Some(ChangedSet { basis, files: files_of(changes) })
}

/// `Vcs::changes` takes an object id, so `HEAD` is resolved first.
fn against_head(vcs: &dyn Vcs, root: &Path) -> Option<ChangedSet> {
    let head = vcs.resolve_revision(root, "HEAD").ok()??;
    let working = vcs.changes(root, &ChangesSince::Revision(head)).ok()??;
    if !working.paths.is_empty() {
        return Some(ChangedSet { basis: WORKING_TREE.into(), files: files_of(working) });
    }
    Some(match vcs.changes(root, &ChangesSince::LastRevision) {
        Ok(Some(last)) => ChangedSet { basis: "HEAD~1...HEAD".into(), files: files_of(last) },
        Ok(None) | Err(_) => ChangedSet { basis: WORKING_TREE.into(), files: Vec::new() },
    })
}

/// Each changed path as a file in the system's order, its hunks attached from the patch; with no patch, every
/// file's ranges are marked unread rather than empty.
fn files_of(changes: Changes) -> Vec<ChangedFile> {
    let mut files: Vec<ChangedFile> = changes
        .paths
        .into_iter()
        .map(|changed| {
            let (status, old_path) = match changed.kind {
                ChangeKind::Added => (ChangeStatus::Added, None),
                ChangeKind::Changed => (ChangeStatus::Modified, None),
                ChangeKind::Deleted => (ChangeStatus::Deleted, None),
                ChangeKind::Renamed { from } => (ChangeStatus::Renamed, Some(from)),
            };
            ChangedFile {
                path: changed.path,
                status,
                old_path,
                ranges: Vec::new(),
                hunks: Vec::new(),
                ranges_unread: false,
            }
        })
        .collect();
    match changes.patch {
        Some(patch) => apply_hunks(&mut files, &patch),
        None => files.iter_mut().for_each(|file| file.ranges_unread = true),
    }
    files
}
