use ccvcslib::RevisionEntryKind as Kind;
use crate::{EntryKind, FileMetadata, FileSourceError};
use super::revision_cannot_follow::revision_cannot_follow;
use super::revision_entries::RevisionEntries;
use super::revision_kind::revision_kind;
use super::revision_size::revision_size;

pub(crate) fn revision_symlink_metadata(
    entries: &RevisionEntries, rel: &[u8], follow: bool,
) -> Result<FileMetadata, FileSourceError> {
    let (kind, size) = match revision_kind(entries, rel).ok_or(FileSourceError::NotFound)? {
        Kind::Folder => (EntryKind::Directory, 0),
        Kind::Link if follow => return Err(revision_cannot_follow(rel)),
        Kind::File | Kind::ExecutableFile if follow => return Err(FileSourceError::NotADirectory),
        Kind::Link => (EntryKind::Symlink, revision_size(entries, rel)?),
        Kind::File | Kind::ExecutableFile => (EntryKind::File, revision_size(entries, rel)?),
        Kind::NestedRepository => return Err(FileSourceError::NotAFile),
    };
    Ok(FileMetadata { kind, size, modified_at: None, identity: None })
}
