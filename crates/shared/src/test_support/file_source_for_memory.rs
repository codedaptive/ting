use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::{memory_entry::MemoryEntry, MemoryFileSource};
use crate::{DirEntry, DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, LinkTarget, UnnamedEntry};

impl FileSource for MemoryFileSource {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        requests
            .iter()
            .map(|request| {
                if let Some(size) = request.size.filter(|&n| n > limit) {
                    return Ok(FileRead {
                        path: request.path.clone(),
                        size,
                        modified_at: None,
                        bytes: None,
                    });
                }
                let (_, entry) = self.resolve(&request.path)?;
                let MemoryEntry::File(bytes) = entry else {
                    return Err(FileSourceError::NotAFile);
                };
                let size = entry.size()?;
                Ok(FileRead {
                    path: request.path.clone(),
                    size,
                    modified_at: self.modified_at,
                    bytes: (size <= limit).then(|| bytes.clone()),
                })
            })
            .collect()
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        let mut listing = DirListing::default();
        visit_children(self, path, |child, name, entry| match name.to_str() {
            Some(name) => listing.entries.push(DirEntry { name: name.to_owned(), kind: entry.kind() }),
            None => listing.unnamed.push(unnamed_entry(self, child, name, entry)),
        })?;
        Ok(listing)
    }

    fn unnamed_paths(&self, path: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        let mut paths = Vec::new();
        visit_children(self, path, |child, name, entry| {
            if name.to_str().is_none() {
                paths.push((unnamed_entry(self, child, name, entry), child.clone()));
            }
        })?;
        Ok(paths)
    }

    fn is_dir(&self, path: &Path) -> bool {
        matches!(self.resolve(path), Ok((_, MemoryEntry::Dir)))
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.resolve(path).map(|(resolved, _)| resolved)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.entry_metadata(self.resolve(path)?)
    }

    fn symlink_metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.entry_metadata(self.entry_at(path)?)
    }

    fn read_link(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        match self.entry_at(path)?.1 {
            MemoryEntry::Link(target) => Ok(target.clone()),
            _ => Err(FileSourceError::NotALink),
        }
    }
}

fn visit_children(
    source: &MemoryFileSource,
    path: &Path,
    mut visit: impl FnMut(&PathBuf, &OsStr, &MemoryEntry),
) -> Result<(), FileSourceError> {
    let (directory, entry) = source.resolve(path)?;
    if !matches!(entry, MemoryEntry::Dir) {
        return Err(FileSourceError::NotADirectory);
    }
    for (child, entry) in source.entries.iter().filter(|(child, _)| child.parent() == Some(&directory)) {
        visit(child, child.file_name().ok_or(FileSourceError::NotFound)?, entry);
    }
    Ok(())
}

fn unnamed_entry(source: &MemoryFileSource, child: &Path, name: &OsStr, entry: &MemoryEntry) -> UnnamedEntry {
    let extension = |path: &Path| path.extension().map(|e| e.as_encoded_bytes().to_vec());
    let mut result = UnnamedEntry {
        kind: entry.kind(),
        extension: extension(child),
        target: None,
        lossy_name: name.to_string_lossy().into_owned(),
    };
    if matches!(entry, MemoryEntry::Link(_)) {
        result.target = Some(match source.resolve(child) {
            Ok((path, target)) => {
                if matches!(target, MemoryEntry::File(_)) {
                    result.extension = extension(&path);
                }
                LinkTarget::Followed(target.kind())
            }
            Err(FileSourceError::NotFound | FileSourceError::NotADirectory) => LinkTarget::Broken,
            Err(_) => LinkTarget::CannotFollow,
        });
    }
    result
}
