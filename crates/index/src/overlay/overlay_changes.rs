use std::path::Path;

use super::overlay_snapshot::overlay_snapshot;
use ::repo_state::{Revision, Vcs, VcsError};
use ::watcher::ChangeSet;

pub fn overlay_changes(
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    holds: &dyn Fn(&str) -> bool,
) -> Result<ChangeSet, VcsError> {
    let (changes, _, _) = overlay_snapshot(vcs, folder, base, holds)?;
    Ok(changes)
}
