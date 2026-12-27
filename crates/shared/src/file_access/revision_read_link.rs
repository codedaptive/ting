use std::path::PathBuf;

use ccvcslib::{RevisionEntryKind as Kind, Vcs};
use crate::{FileSourceError, RevisionFileSource};
use super::revision_cannot_follow::revision_cannot_follow;
use super::revision_kind::revision_kind;

pub(crate) fn revision_read_link(
    source: &RevisionFileSource<'_, impl Vcs + ?Sized>, rel: &str, follow: bool,
) -> Result<PathBuf, FileSourceError> {
    let revision = source.revision.ok_or(FileSourceError::NotFound)?;
    match revision_kind(source.vcs, source.root, revision, rel)? {
        None => Err(FileSourceError::NotFound),
        Some(Kind::Link) if follow => Err(revision_cannot_follow(rel)),
        Some(Kind::File | Kind::ExecutableFile) if follow => Err(FileSourceError::NotADirectory),
        Some(Kind::Link) => link_target(source.file_content(revision, rel)?),
        Some(_) => Err(FileSourceError::NotALink),
    }
}

#[cfg(unix)]
fn link_target(bytes: Vec<u8>) -> Result<PathBuf, FileSourceError> {
    use std::os::unix::ffi::OsStringExt;
    Ok(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
}

#[cfg(not(unix))]
fn link_target(bytes: Vec<u8>) -> Result<PathBuf, FileSourceError> {
    String::from_utf8(bytes).map(PathBuf::from).map_err(|error| FileSourceError::Io(error.to_string()))
}
