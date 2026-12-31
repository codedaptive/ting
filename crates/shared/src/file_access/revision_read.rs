use std::path::Path;

use ccvcslib::{RevisionEntry, RevisionEntryKind as Kind, Vcs};
use crate::{FileRead, FileRequest, FileSourceError};
use super::revision_entries::RevisionEntries;
use super::revision_kind::revision_kind;
use super::revision_no_contents::revision_no_contents;
use super::revision_sized_entry::revision_sized_entry;
use super::revision_vcs_error::revision_vcs_error;

pub(crate) fn revision_read(
    vcs: &(impl Vcs + ?Sized), root: &Path, entries: &Result<&RevisionEntries, FileSourceError>,
    requests: &[(&FileRequest, &[u8])], limit: u64,
) -> Vec<Result<FileRead, FileSourceError>> {
    let read = |request: &FileRequest, size, bytes| -> Result<FileRead, FileSourceError> {
        Ok(FileRead { path: request.path.clone(), size, modified_at: None, bytes })
    };
    let mut ids = Vec::new();
    let mut queued = Vec::new();
    let mut results: Vec<_> = requests.iter().enumerate().map(|(index, &(request, rel))| {
        let (entry, size) = sized_file(entries.as_ref().map_err(Clone::clone)?, rel)?;
        if size <= limit {
            ids.push(entry.id.clone());
            queued.push((index, request, size));
        }
        read(request, size, None)
    }).collect();
    if ids.is_empty() {
        return results;
    }
    match vcs.stored_contents_up_to(root, &ids, limit.saturating_add(1)) {
        Ok(contents) => {
            let mut contents = contents.into_iter();
            for (index, request, size) in queued {
                results[index] = match contents.next() {
                    Some(bytes) => read(request, size, Some(bytes)),
                    None => Err(revision_no_contents(requests[index].1)),
                };
            }
        }
        Err(error) => {
            for (index, ..) in queued {
                results[index] = Err(revision_vcs_error(&error));
            }
        }
    }
    results
}

fn sized_file<'e>(entries: &'e RevisionEntries, rel: &[u8]) -> Result<(&'e RevisionEntry, u64), FileSourceError> {
    match revision_kind(entries, rel).ok_or(FileSourceError::NotFound)? {
        Kind::File | Kind::ExecutableFile => (),
        _ => return Err(FileSourceError::NotAFile),
    }
    revision_sized_entry(entries, rel)
}
