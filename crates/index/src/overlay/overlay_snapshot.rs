use std::collections::BTreeSet;
use std::path::Path;

use super::links_into::links_into;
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
    let targets: BTreeSet<&str> = diff.iter().map(|c| c.path.as_str()).chain(gone.iter().copied()).collect();
    let (mut changed, rest): (Vec<String>, Vec<String>) =
        targets.iter().map(|p| String::from(*p)).partition(|p| holds(p));
    changed.extend(links_into(vcs, folder, &targets, holds)?);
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
