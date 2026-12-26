use ccvcslib::{RevisionEntryKind as Kind, Vcs};
use crate::{EntryKind, FileMetadata, FileSourceError, RevisionFileSource};
use super::revision_kind::revision_kind;

pub(crate) fn revision_symlink_metadata(
    source: &RevisionFileSource<'_, impl Vcs>, rel: &str, follow: bool,
) -> Result<FileMetadata, FileSourceError> {
    let revision = source.revision.ok_or(FileSourceError::NotFound)?;
    let (kind, size) = match revision_kind(source.vcs, source.root, revision, rel)? {
        None => return Err(FileSourceError::NotFound),
        Some(Kind::Folder) => (EntryKind::Directory, 0),
        Some(Kind::Link) if follow => {
            return Err(FileSourceError::Io(format!("cannot follow the link {rel} at the revision")))
        }
        Some(Kind::File | Kind::ExecutableFile) if follow => return Err(FileSourceError::NotADirectory),
        Some(Kind::Link) => (EntryKind::Symlink, source.file_content(revision, rel)?.0),
        Some(Kind::File | Kind::ExecutableFile) => (EntryKind::File, source.file_content(revision, rel)?.0),
        Some(Kind::NestedRepository) => return Err(FileSourceError::NotAFile),
    };
    Ok(FileMetadata { kind, size, modified_at: None, identity: None })
}
