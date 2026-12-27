use ccvcslib::{RevisionEntryKind as Kind, Vcs};
use crate::{FileRead, FileRequest, FileSourceError, RevisionFileSource};
use super::revision_kind::revision_kind;

pub(crate) fn revision_read(
    source: &RevisionFileSource<'_, impl Vcs + ?Sized>, request: &FileRequest, rel: &str, limit: u64,
) -> Result<FileRead, FileSourceError> {
    let read = |size, bytes| FileRead { path: request.path.clone(), size, modified_at: None, bytes };
    if let Some(size) = request.size.filter(|&n| n > limit) {
        return Ok(read(size, None));
    }
    let revision = source.revision.ok_or(FileSourceError::NotFound)?;
    match revision_kind(source.vcs, source.root, revision, rel)? {
        None => return Err(FileSourceError::NotFound),
        Some(Kind::File | Kind::ExecutableFile) => (),
        _ => return Err(FileSourceError::NotAFile),
    }
    let size = source.file_size(revision, rel)?;
    if size > limit {
        return Ok(read(size, None));
    }
    Ok(read(size, Some(source.file_content(revision, rel)?)))
}
