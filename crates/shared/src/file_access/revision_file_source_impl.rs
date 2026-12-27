use std::path::{Path, PathBuf};

use ccvcslib::{RevisionEntryKind as Kind, Vcs};
use crate::{DirEntry, DirListing, EntryKind, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use super::revision_canonical::revision_canonical;
use super::revision_ends_in_separator::revision_ends_in_separator;
use super::revision_file_source::RevisionFileSource;
use super::revision_kind::revision_kind;
use super::revision_read::revision_read;
use super::revision_read_link::revision_read_link;
use super::revision_symlink_metadata::revision_symlink_metadata;

impl<V: Vcs + Sync + ?Sized> FileSource for RevisionFileSource<'_, V> {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        let mut held = Vec::new();
        let mut indices = Vec::new();
        let mut results = Vec::with_capacity(requests.len());
        for request in requests {
            results.push(match self.left_out(&request.path) {
                Err(error) => Err(error),
                Ok(None) => {
                    indices.push(results.len());
                    held.push(request.clone());
                    Err(FileSourceError::NotFound)
                }
                Ok(Some(rel)) => revision_read(self, request, &rel, limit),
            });
        }
        if !held.is_empty() {
            for (index, result) in indices.into_iter().zip(self.held.read_files(&held, limit)) {
                results[index] = result;
            }
        }
        results
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        let Some(rel) = self.relative(path)? else { return self.held.list_directory(path) };
        let held = (self.is_held)(&rel);
        let (mut listing, children) = if held {
            (self.held.list_directory(path)?, self.children(&rel, true)?)
        } else {
            let children = self.children(&rel, false)?;
            let entries = self.held.list_directory(path).map(|listing| listing.entries).unwrap_or_default();
            (DirListing { entries, unnamed: Vec::new() }, children)
        };
        let child_held = |entry: &DirEntry| {
            if rel.is_empty() { (self.is_held)(&entry.name) }
            else { (self.is_held)(&format!("{rel}/{}", entry.name)) }
        };
        listing.entries.retain(child_held);
        listing.entries.extend(children.into_iter().filter(|e| !child_held(e)));
        listing.entries.sort();
        Ok(listing)
    }

    fn is_dir(&self, path: &Path) -> bool {
        let Ok(rel) = self.left_out(path) else { return false };
        let Some(rel) = rel else { return self.held.is_dir(path) };
        self.revision.is_some_and(|rev| matches!(revision_kind(self.vcs, self.root, rev, &rel), Ok(Some(Kind::Folder))))
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        let Some(rel) = self.left_out(path)? else { return self.held.canonicalize(path) };
        revision_canonical(self.vcs, self.root, self.revision.ok_or(FileSourceError::NotFound)?, &rel, self.held)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        let Some(rel) = self.left_out(path)? else { return self.held.metadata(path) };
        let revision = self.revision.ok_or(FileSourceError::NotFound)?;
        let (kind, size) = match revision_kind(self.vcs, self.root, revision, &rel)? {
            None => return Err(FileSourceError::NotFound),
            Some(Kind::Folder) => (EntryKind::Directory, 0),
            Some(Kind::File | Kind::ExecutableFile) => {
                (EntryKind::File, self.file_size(revision, &rel)?)
            }
            _ => return Err(FileSourceError::NotAFile),
        };
        Ok(FileMetadata { kind, size, modified_at: None, identity: None })
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        let Some(rel) = self.left_out(path)? else { return self.held.symlink_metadata(path) };
        revision_symlink_metadata(self, &rel, revision_ends_in_separator(path))
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        let Some(rel) = self.left_out(path)? else { return self.held.read_link(path) };
        revision_read_link(self, &rel, revision_ends_in_separator(path))
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        let Some(rel) = self.left_out(path)? else { return self.held.unnamed_paths(path) };
        self.children(&rel, false).map(|_| Vec::new())
    }
}
