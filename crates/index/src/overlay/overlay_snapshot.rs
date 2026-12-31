use std::cell::LazyCell;
use std::path::Path;

use super::read_sparse_membership::read_sparse_membership;

use ::repo_state::{vcs_changes_since, Revision, Vcs, VcsChanges, VcsError};
use ::watcher::ChangeSet;

pub(super) fn overlay_snapshot(
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    holds: &dyn Fn(&str) -> bool,
) -> Result<(ChangeSet, Revision, String), VcsError> {
    let VcsChanges { head, dirty, gone, targets, links } = vcs_changes_since(vcs, folder, base, holds)?;
    let membership = LazyCell::new(|| read_sparse_membership(vcs, folder));
    let (mut changed, rest): (Vec<String>, Vec<String>) = targets.into_iter().partition(|p| {
        holds(p) || (!gone.contains(p) && membership.holds(p) == Some(false))
    });
    changed.extend(links);
    changed.sort_unstable();
    changed.dedup();
    let changes = ChangeSet {
        added: Vec::new(),
        changed,
        removed: rest.into_iter().filter(|p| gone.contains(p.as_str())).collect(),
        full_rescan: false,
    };
    let checkpoint = serde_json::json!({"commit": head.0, "paths": dirty}).to_string();
    Ok((changes, head, checkpoint))
}
