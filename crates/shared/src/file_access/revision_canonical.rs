use std::path::{Path, PathBuf};

use ccvcslib::{Revision, RevisionEntryKind, Vcs};
use crate::FileSourceError::{self, NotFound};
use super::revision_cannot_follow::revision_cannot_follow;
use super::revision_kind::revision_kind;

pub(crate) fn revision_canonical(
    vcs: &(impl Vcs + ?Sized), root: &Path, revision: &Revision, rel: &str,
) -> Result<PathBuf, FileSourceError> {
    let ends = rel.match_indices('/').map(|(i, _)| i).chain([rel.len()]);
    for end in ends {
        let prefix = &rel[..end];
        match revision_kind(vcs, root, revision, prefix)?.ok_or(NotFound)? {
            RevisionEntryKind::Link => return Err(revision_cannot_follow(prefix)),
            RevisionEntryKind::Folder => (),
            _ if end < rel.len() => return Err(NotFound),
            _ => (),
        }
    }
    Ok(root.join(rel))
}
