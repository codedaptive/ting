//! `moved_files`: which of an answer's used files differ between the recorded revision and the working tree.

use ::ccvcslib::{ChangeKind, ChangesSince, Revision, Vcs};
use shared_model::FileRecord;
use std::collections::HashSet;
use std::path::Path;

/// The paths of `used`, in the order given, that the changes from revision `recorded` to the working tree at `root`
/// list, as the changed path or as a rename's `from`: the files an answer that cannot wait for a catch-up lists as
/// stale after the folder's revision moved (server spec rule 55). Empty when `recorded` is empty (no revision to
/// compare with) or the changes cannot be read.
pub fn moved_files(vcs: &dyn Vcs, root: &Path, recorded: &str, used: &[FileRecord]) -> Vec<String> {
    if recorded.is_empty() {
        return Vec::new();
    }
    let Ok(Some(changes)) = vcs.changes(root, &ChangesSince::Revision(Revision(recorded.into()))) else {
        return Vec::new();
    };
    let listed: HashSet<&str> = changes
        .paths
        .iter()
        .flat_map(|changed| {
            let from = match &changed.kind {
                ChangeKind::Renamed { from } => Some(from.as_str()),
                _ => None,
            };
            std::iter::once(changed.path.as_str()).chain(from)
        })
        .collect();
    used.iter().filter(|record| listed.contains(record.path.as_str())).map(|record| record.path.clone()).collect()
}
