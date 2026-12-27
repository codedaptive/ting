use std::collections::BTreeSet;
use std::path::Path;

use ccvcslib::{Revision, RevisionEntryKind as Kind, Vcs};
use crate::{DirEntry, EntryKind, FileSourceError};
use super::revision_kind::revision_kind;

pub(crate) fn revision_listing(
    vcs: &(impl Vcs + ?Sized), root: &Path, revision: &Revision, rel: &str,
) -> Result<Vec<DirEntry>, FileSourceError> {
    let bytes = vcs.file_bytes_at_revision(root, revision, rel)
        .map_err(|error| FileSourceError::Io(format!("{error:?}")))?
        .unwrap_or_default();
    let names: BTreeSet<_> = bytes.split(|&b| b == b'\n').skip(2)
        .filter_map(|line| std::str::from_utf8(line).ok())
        .map(|name| name.strip_suffix('/').unwrap_or(name))
        .filter(|name| !name.is_empty())
        .collect();
    let mut entries = Vec::new();
    for name in names {
        let child = if rel.is_empty() { name.to_owned() } else { format!("{rel}/{name}") };
        let kind = match revision_kind(vcs, root, revision, &child)? {
            None => continue,
            Some(Kind::File | Kind::ExecutableFile) => EntryKind::File,
            Some(Kind::Folder) => EntryKind::Directory,
            Some(Kind::Link) => EntryKind::Symlink,
            Some(Kind::NestedRepository) => EntryKind::Other,
        };
        entries.push(DirEntry { name: name.into(), kind });
    }
    Ok(entries)
}
