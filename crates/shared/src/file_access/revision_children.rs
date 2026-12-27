use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use ccvcslib::{RevisionEntryKind as Kind, Vcs};
use crate::{DirEntry, FileSource, FileSourceError, RevisionFileSource, UnnamedEntry};
use super::held_children::held_children;
use super::revision_kind::revision_kind;
use super::revision_listing::revision_listing;

type Children = (Vec<DirEntry>, Vec<(UnnamedEntry, PathBuf)>);

pub(crate) fn revision_children(
    source: &RevisionFileSource<'_, impl Vcs + ?Sized>, path: &Path, rel: &[u8], holder: Option<&dyn FileSource>,
) -> Result<Children, FileSourceError> {
    let (held, left_out) = if let Some(holder) = holder {
        let held = (holder.list_directory(path)?.entries, holder.unnamed_paths(path)?);
        (held, tree_children(source, path, rel, true)?)
    } else {
        let left_out = tree_children(source, path, rel, false)?;
        let held = match source.held {
            Some(held) => (
                empty_if_missing(held.source.list_directory(path))?.entries,
                empty_if_missing(held.source.unnamed_paths(path))?,
            ),
            None => Children::default(),
        };
        (held, left_out)
    };
    let is_held = |child: &[u8]| source.is_held(child);
    let mut entries = held_children(rel, held.0, left_out.0, |entry| entry.name.as_bytes(), is_held);
    let mut unnamed = held_children(rel, held.1, left_out.1, |(_, raw)| {
        raw.file_name().map(OsStr::as_encoded_bytes).unwrap_or_default()
    }, is_held);
    entries.sort();
    unnamed.sort();
    Ok((entries, unnamed))
}

fn empty_if_missing<T: Default>(result: Result<T, FileSourceError>) -> Result<T, FileSourceError> {
    match result {
        Err(FileSourceError::NotFound | FileSourceError::NotADirectory) => Ok(T::default()),
        other => other,
    }
}

fn tree_children(
    source: &RevisionFileSource<'_, impl Vcs + ?Sized>, path: &Path, rel: &[u8], held: bool,
) -> Result<Children, FileSourceError> {
    if held && source.revision.is_none() {
        return Ok(Children::default());
    }
    let entries = source.entries()?;
    match revision_kind(entries, rel) {
        Some(Kind::Folder) => Ok(revision_listing(entries, path, rel)),
        _ if held => Ok(Children::default()),
        None => Err(FileSourceError::NotFound),
        _ => Err(FileSourceError::NotADirectory),
    }
}
