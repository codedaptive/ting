use std::path::{Path, PathBuf};

use ccvcslib::{RevisionEntryKind as Kind, Vcs};
use crate::FileSourceError;
use super::revision_cannot_follow::revision_cannot_follow;
use super::revision_entries::RevisionEntries;
use super::revision_kind::revision_kind;
use super::revision_no_contents::revision_no_contents;
use super::revision_sized_entry::revision_sized_entry;
use super::revision_vcs_error::revision_vcs_error;

pub(crate) fn revision_read_link(
    vcs: &(impl Vcs + ?Sized), root: &Path, entries: &RevisionEntries, rel: &[u8], follow: bool,
) -> Result<PathBuf, FileSourceError> {
    match revision_kind(entries, rel).ok_or(FileSourceError::NotFound)? {
        Kind::Link if follow => return Err(revision_cannot_follow(rel)),
        Kind::File | Kind::ExecutableFile if follow => return Err(FileSourceError::NotADirectory),
        Kind::Link => (),
        _ => return Err(FileSourceError::NotALink),
    }
    let (entry, size) = revision_sized_entry(entries, rel)?;
    let contents = vcs.stored_contents_up_to(root, &[entry.id.clone()], size.saturating_add(1))
        .map_err(revision_vcs_error)?;
    link_target(contents.into_iter().next().ok_or_else(|| revision_no_contents(rel))?)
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
