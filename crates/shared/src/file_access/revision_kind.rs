use std::path::Path;

use ccvcslib::{Revision, RevisionEntryKind, Vcs};
use crate::FileSourceError;

pub(crate) fn revision_kind(
    vcs: &(impl Vcs + ?Sized), root: &Path, revision: &Revision, rel: &str,
) -> Result<Option<RevisionEntryKind>, FileSourceError> {
    if rel.is_empty() {
        return Ok(Some(RevisionEntryKind::Folder));
    }
    vcs.tree_entry(root, revision, Path::new(rel))
        .map(|entry| entry.map(|e| e.kind))
        .map_err(|error| FileSourceError::Io(format!("{error:?}")))
}
