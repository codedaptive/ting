use std::path::{Path, PathBuf, MAIN_SEPARATOR};

use ccvcslib::{Revision, RevisionEntryKind as Kind, Vcs};
use crate::{DirEntry, DirListing, EntryKind, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError};
use super::revision_canonical::revision_canonical;
use super::revision_kind::revision_kind;
use super::revision_listing::revision_listing;
use super::revision_read::revision_read;

pub struct RevisionFileSource<'a, V: Vcs> {
    pub vcs: &'a V,
    pub root: &'a Path,
    pub revision: Option<&'a Revision>,
    pub held: &'a dyn FileSource,
    pub is_held: &'a (dyn Fn(&str) -> bool + Sync),
}

impl<V: Vcs> RevisionFileSource<'_, V> {
    fn relative(&self, path: &Path) -> Result<String, FileSourceError> {
        path.strip_prefix(self.root).ok().and_then(Path::to_str)
            .map(|rel| rel.replace(MAIN_SEPARATOR, "/"))
            .ok_or(FileSourceError::NotFound)
    }

    pub(super) fn file_content(&self, revision: &Revision, rel: &str) -> Result<(u64, Vec<u8>), FileSourceError> {
        let bytes = self.vcs.file_bytes_at_revision(self.root, revision, rel)
            .map_err(|error| FileSourceError::Io(format!("{error:?}")))?
            .ok_or(FileSourceError::NotFound)?;
        let size = u64::try_from(bytes.len()).map_err(|error| FileSourceError::Io(error.to_string()))?;
        Ok((size, bytes))
    }

    fn children(&self, rel: &str, held: bool) -> Result<Vec<DirEntry>, FileSourceError> {
        let Some(revision) = self.revision else {
            return if held { Ok(vec![]) } else { Err(FileSourceError::NotFound) };
        };
        match revision_kind(self.vcs, self.root, revision, rel)? {
            Some(Kind::Folder) => revision_listing(self.vcs, self.root, revision, rel),
            _ if held => Ok(vec![]),
            None => Err(FileSourceError::NotFound),
            _ => Err(FileSourceError::NotADirectory),
        }
    }
}

impl<V: Vcs + Sync> FileSource for RevisionFileSource<'_, V> {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        let mut held = Vec::new();
        let mut indices = Vec::new();
        let mut results = Vec::with_capacity(requests.len());
        for request in requests {
            results.push(match self.relative(&request.path) {
                Err(error) => Err(error),
                Ok(rel) if (self.is_held)(&rel) => {
                    indices.push(results.len());
                    held.push(request.clone());
                    Err(FileSourceError::NotFound)
                }
                Ok(rel) => revision_read(self, request, &rel, limit),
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
        let rel = self.relative(path)?;
        let held = (self.is_held)(&rel);
        let (mut listing, children) = if held {
            (self.held.list_directory(path)?, self.children(&rel, true)?)
        } else {
            let children = self.children(&rel, false)?;
            (self.held.list_directory(path).unwrap_or_default(), children)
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
        let Ok(rel) = self.relative(path) else { return false };
        if (self.is_held)(&rel) {
            return self.held.is_dir(path);
        }
        self.revision.is_some_and(|rev| matches!(revision_kind(self.vcs, self.root, rev, &rel), Ok(Some(Kind::Folder))))
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        let rel = self.relative(path)?;
        if (self.is_held)(&rel) {
            return self.held.canonicalize(path);
        }
        revision_canonical(self.vcs, self.root, self.revision.ok_or(FileSourceError::NotFound)?, &rel)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        let rel = self.relative(path)?;
        if (self.is_held)(&rel) {
            return self.held.metadata(path);
        }
        let revision = self.revision.ok_or(FileSourceError::NotFound)?;
        let (kind, size) = match revision_kind(self.vcs, self.root, revision, &rel)? {
            None => return Err(FileSourceError::NotFound),
            Some(Kind::Folder) => (EntryKind::Directory, 0),
            Some(Kind::File | Kind::ExecutableFile) => {
                (EntryKind::File, self.file_content(revision, &rel)?.0)
            }
            _ => return Err(FileSourceError::NotAFile),
        };
        Ok(FileMetadata { kind, size, modified_at: None, identity: None })
    }
}
