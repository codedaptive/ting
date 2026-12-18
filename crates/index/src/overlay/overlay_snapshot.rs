use std::collections::BTreeSet;
use std::path::Path;

use ::repo_state::{ChangeKind, Revision, Vcs, VcsError};
use ::watcher::ChangeSet;

pub(super) fn overlay_snapshot(
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    holds: &dyn Fn(&str) -> bool,
) -> Result<(ChangeSet, Revision, String), VcsError> {
    let head = vcs.revision(folder)?;
    let diff = vcs.changed_between(folder, base, &head)?;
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
    let changes = ChangeSet {
        added: Vec::new(),
        changed: changed.into_iter().map(String::from).collect(),
        removed: rest.into_iter().filter(|p| gone.contains(p)).map(String::from).collect(),
        full_rescan: false,
    };
    let checkpoint = serde_json::json!({"commit": head.0, "paths": dirty}).to_string();
    Ok((changes, head, checkpoint))
}
