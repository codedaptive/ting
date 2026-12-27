use std::path::Path;

use ccvcslib::{Revision, Vcs};
use crate::FileSourceError;
use super::revision_entries::RevisionEntries;
use super::revision_vcs_error::revision_vcs_error;

pub(crate) fn load_revision_entries(
    vcs: &(impl Vcs + ?Sized), root: &Path, revision: &Revision,
) -> Result<RevisionEntries, FileSourceError> {
    let entries = vcs.files_at_revision(root, revision)
        .map_err(revision_vcs_error)?;
    Ok(entries.into_iter().map(|entry| (entry.path_bytes().to_vec(), entry)).collect())
}
