use std::collections::BTreeSet;
use std::path::Path;

use super::{links_into, VcsChanges};
use crate::{ChangeKind, Revision, Vcs, VcsError};

pub fn vcs_changes_since(
    vcs: &dyn Vcs,
    folder: &Path,
    from: &Revision,
    holds: &dyn Fn(&str) -> bool,
) -> Result<VcsChanges, VcsError> {
    let head = vcs.revision(folder)?;
    let diff = vcs.changed_between(folder, from, &head)?;
    let dirty = vcs.dirty_paths(folder)?;
    let gone: BTreeSet<String> = diff
        .iter()
        .filter(|change| change.kind == ChangeKind::Deleted)
        .map(|change| change.path.clone())
        .chain(dirty.iter().cloned())
        .collect();
    let targets: BTreeSet<String> = diff
        .into_iter()
        .map(|change| change.path)
        .chain(gone.iter().cloned())
        .collect();
    let links = links_into(vcs, folder, &targets.iter().map(String::as_str).collect(), holds)?;
    Ok(VcsChanges { head, dirty, gone, targets, links })
}
